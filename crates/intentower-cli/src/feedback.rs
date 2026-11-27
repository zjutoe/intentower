//! T30: the repair feedback packet.
//!
//! One round of repair gets exactly one input: this packet. It carries the
//! failed obligations of *this* round, their real sequent text, the model
//! fragment to change, and the tool's own words — and nothing else. The whole
//! point is the byte budget (`BUDGET`): a packet that would exceed it is
//! refused loudly rather than silently truncated, because a truncated proof
//! obligation is a different proof obligation.
//!
//! This is the machine half of `prompts/repair.md`; the prompt states the same
//! rules for the human and the agent, the tests keep the two in step.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::gate::provenance::{MODEL_SOURCE, PO_ARTIFACT};
use crate::po::{self, Po};
use crate::report;

/// Approved P4 parameter (docs/rossi-smoke.md §27): one feedback round ≤ 8 KB.
pub const BUDGET: usize = 8192;

/// Which failures to quote in full, most actionable first. A refuted
/// obligation is a real counterexample; an undecided one is a gap in our
/// method. Both matter more than a long list of ids.
const PRIORITY: &[&str] = &[
    "NOT_DISCHARGED",
    "MISSING",
    "STALE",
    "TOOL_ERROR",
    "TIMEOUT",
    "UNKNOWN",
    "UNSUPPORTED",
];

/// At most this many obligations are quoted in full per round. Everything
/// else is reported by type and count, which is what makes the budget hold
/// when a model grows.
const MAX_QUOTED_KINDS: usize = 2;

/// Where a repair round writes its own report. The packet must not tell the
/// agent to overwrite the report it was rendered from — that would destroy
/// the evidence of the round that failed.
const ROUND_OUT: &str = "artifacts/refine/report.json";

/// T34: the escalation table. Every status the verifier can emit appears here
/// exactly once — a test compares this list against [`Status`], so a failure
/// can never end up with no prescribed next step.
///
/// The input to the mapping is the gate report and the loop counters. What the
/// agent says about its own work is not an input: only a re-run of `gate` can
/// change a row of this table.
pub const ESCALATION: &[(&str, &str)] = &[
    (
        "SMT_DISCHARGED",
        "无需动作。只有 baseline 未变、且报告可追溯到当前输入时，这条才算数。",
    ),
    (
        "NOT_DISCHARGED",
        "取 cvc5 给出的候选反例，交人类判断缺的是约束还是粘合关系；不得为消迹添加猜测性约束。",
    ),
    (
        "UNSUPPORTED",
        "缩小模型或交专家：这是 F0 的覆盖边界，不是模型错误。不得扩大 F0、不得改判分类、不得跳过该义务。",
    ),
    (
        "UNKNOWN",
        "保留不确定性，不得记为通过。缩小问题或调整求解参数后再试一轮；仍 UNKNOWN 即交人类。",
    ),
    (
        "TIMEOUT",
        "按 UNKNOWN 处理，并记录超时秒数。超时既不是通过，也不是失败证据。",
    ),
    (
        "TOOL_ERROR",
        "先修工具链（rossi / cvc5 版本、退出码、输入格式）。本轮判定不可信，不进入修复回路。",
    ),
    (
        "STALE",
        "证据与当前输入不一致：先重跑 gate 再谈下一步；旧报告不得作为依据。",
    ),
    (
        "MISSING",
        "义务清单与文本不一致，或 POG 覆盖存疑：停止修复，交强模型 / 专家复核 POG。",
    ),
];

/// True when the report no longer traces to the inputs it was produced from.
/// One definition, shared by [`next_step`] and [`escalation`].
pub fn is_stale(report: &Value) -> bool {
    !report::freshness(report).is_empty()
}

/// The one next step for a round, decided by its failure categories, whether
/// the report still traces to its inputs, and the loop counters. Ordered
/// precedence, first match wins:
///
/// 1. the report is not traceable to the current inputs -> re-establish the
///    verdict first; every row below would rest on evidence that no longer holds
/// 2. no failures at all -> nothing to escalate
/// 3. a status that is not in [`ESCALATION`] -> stop; an unclassified failure
///    must not be folded into a neighbouring category
/// 4. `UNSUPPORTED` / `MISSING` -> expert, or shrink the model
/// 5. `TOOL_ERROR` / `STALE` -> the verdict itself is untrustworthy
/// 6. the loop ran out of verifications or repairs, or Pi failed -> Codex
///    Review, because repeating the same attempt is not a plan
/// 7. otherwise -> another repair round, if the loop still has budget
pub fn next_step(report: &Value, stop_reason: &str, stale: bool) -> &'static str {
    if stale {
        return "TOOLCHAIN_FIRST";
    }
    let groups = grouped(report);
    if groups.is_empty() {
        if matches!(
            report::result(report)["status"].as_str(),
            Some("PASS" | "ALL_DISCHARGED")
        ) {
            return if report::operation(report) == Some(report::Operation::Gate) {
                "NONE"
            } else {
                "RUN_GATE"
            };
        }
        let has_issue = |code: &str| {
            report["issues"]
                .as_array()
                .is_some_and(|issues| issues.iter().any(|issue| issue["code"] == code))
        };
        if report["build_ok"] == true
            && !has_issue("PARSE_FAILURE")
            && !has_issue("TOOL_ERROR")
            && ["ZERO_PO", "MISSING_PO", "NO_BPO_FILE"]
                .iter()
                .any(|code| has_issue(code))
        {
            return "EXPERT_OR_SHRINK";
        }
        return "TOOLCHAIN_FIRST";
    }
    if groups
        .keys()
        .any(|status| !ESCALATION.iter().any(|(known, _)| *known == status))
    {
        return "UNCLASSIFIED_STOP";
    }
    if groups.contains_key("UNSUPPORTED") || groups.contains_key("MISSING") {
        return "EXPERT_OR_SHRINK";
    }
    if groups.contains_key("TOOL_ERROR") || groups.contains_key("STALE") {
        return "TOOLCHAIN_FIRST";
    }
    if stop_reason.contains("cap_exhausted") || stop_reason == "pi_error" {
        return "CODEX_REVIEW";
    }
    "REPAIR_ROUND"
}

/// Render the escalation record for one round: the table of prescribed next
/// steps, the single decided step, and what the loop counters say. Deterministic
/// for the same report and counters.
pub fn escalation(
    report: &Value,
    stop_reason: &str,
    verifications: usize,
    repairs: usize,
) -> String {
    let groups = grouped(report);
    let result = report::result(report);
    let verdict = result["status"].as_str().unwrap_or("?");
    let step = next_step(report, stop_reason, is_stale(report));
    let mut out = String::new();
    out.push_str("# 下一步（升级路径）\n\n");
    out.push_str(&format!(
        "- 模型：`{}`，本轮判定 `{verdict}`\n- 编排器用量：验证 {verifications} 次，修复 {repairs} 次\n- 停止原因：`{stop_reason}`\n- **下一步：`{step}`**\n\n",
        report["model_id"].as_str().unwrap_or("?")
    ));
    match report::operation(report) {
        Some(report::Operation::Gate) => out.push_str("依据为 Gate 报告与编排器计数器。\n\n"),
        Some(report::Operation::Verify) => {
            out.push_str("依据为 verify 的模型义务检查。验收需运行 gate。\n\n")
        }
        None => out.push_str("历史报告的运行命令无法确认。验收需运行 gate。\n\n"),
    }

    let stale_note = report::freshness(report);
    if !stale_note.is_empty() {
        out.push_str(&format!(
            "本报告已不可追溯到当前输入（`STALE`），下面的判定只作参考：{}\n\n",
            stale_note.join("; ")
        ));
    }

    if groups.is_empty() && !matches!(verdict, "PASS" | "ALL_DISCHARGED") {
        out.push_str("需检查整轮判定理由：\n");
        for reason in result["reasons"].as_array().into_iter().flatten() {
            out.push_str(&format!("- {}\n", reason.as_str().unwrap_or("?")));
        }
    } else if groups.is_empty() {
        out.push_str("本轮没有未通过的义务，没有需要升级的失败类别。\n\n");
    } else {
        out.push_str("| 状态 | 条数 | 确定下一步 |\n|---|---|---|\n");
        for (status, ids) in &groups {
            let step_text = ESCALATION
                .iter()
                .find(|(known, _)| *known == status)
                .map(|(_, text)| (*text).to_string())
                .unwrap_or_else(|| {
                    "不在升级表内：停止自动流程，交人类为它定规则。不得当作已通过，也不得并入相近类别。"
                        .to_string()
                });
            out.push_str(&format!("| `{status}` | {} | {step_text} |\n", ids.len()));
        }
        out.push('\n');
    }

    if step == "NONE" && repairs > 0 {
        out.push_str(&format!(
            "本轮之前已修复 {repairs} 次并通过：改动的是 M1，闭环要人类读过 diff 才算成立，不由 Agent 自行认定。\n"
        ));
    }
    if !matches!(verdict, "PASS" | "ALL_DISCHARGED")
        && (repairs > 0 || stop_reason.contains("cap_exhausted"))
    {
        out.push_str(&format!(
            "重复失败：已修复 {repairs} 次、验证 {verifications} 次仍未通过。自动修复到此为止，交 Codex Review / 人类复核，并保留全部轮次证据。\n"
        ));
    }
    out
}

/// Group the not-discharged obligations by status.
pub fn grouped(report: &Value) -> BTreeMap<String, Vec<String>> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in report["obligations"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        let status = row["status"].as_str().unwrap_or("?").to_string();
        if status == "SMT_DISCHARGED" {
            continue;
        }
        groups
            .entry(status)
            .or_default()
            .push(row["id"].as_str().unwrap_or("?").to_string());
    }
    groups
}

/// The statuses to quote in full, in PRIORITY order, at most MAX_QUOTED_KINDS.
fn quoted_statuses(groups: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut ordered: Vec<&String> = groups.keys().collect();
    ordered.sort_by_key(|status| {
        (
            PRIORITY.iter().position(|p| p == status).unwrap_or(99),
            status.as_str(),
        )
    });
    ordered
        .iter()
        .take(MAX_QUOTED_KINDS)
        .map(|status| (*status).to_string())
        .collect()
}

/// Load every obligation the report's pinned `.bpo` files contain, keyed by
/// the same id the report uses.
fn sequents(report: &Value) -> Result<BTreeMap<String, Po>, String> {
    let dirs: Vec<PathBuf> = report::recorded(report)
        .iter()
        .filter(|input| input.role == PO_ARTIFACT)
        .filter_map(|input| Path::new(&input.path).parent())
        .map(PathBuf::from)
        .collect();
    if dirs.is_empty() {
        return Err(
            "the report pins no .bpo file: the obligation text cannot be recovered".to_string(),
        );
    }
    let mut found = BTreeMap::new();
    for dir in dirs {
        for po in po::load_project(&dir)? {
            found.insert(po.full_id(), po);
        }
    }
    Ok(found)
}

struct RepairSources {
    files: Vec<(String, String)>,
    writable: usize,
}

/// Select one refinement leaf from parsed components, never from comments or
/// filenames. A writable file must contain only that component.
fn repair_sources(report: &Value) -> Result<RepairSources, String> {
    let inputs = report::recorded(report);
    let mut sources: Vec<_> = inputs
        .iter()
        .filter(|input| input.role == MODEL_SOURCE)
        .collect();
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    let mut files = Vec::new();
    let mut component_names = BTreeSet::new();
    let mut machines = BTreeMap::new();
    let mut component_counts = Vec::new();
    for input in sources {
        let body = std::fs::read_to_string(&input.path)
            .map_err(|err| format!("cannot read model source {}: {err}", input.path))?;
        if crate::gate::provenance::sha256(body.as_bytes()) != input.sha256 {
            return Err(format!(
                "model source changed while preparing feedback: {}",
                input.path
            ));
        }
        let components = rossi::parser::parse_components(&body)
            .map_err(|err| format!("cannot parse model source {}: {err}", input.path))?;
        component_counts.push(components.len());
        for component in components {
            if !component_names.insert(component.name().to_string()) {
                return Err(format!(
                    "ambiguous component name in repair sources: {}",
                    component.name()
                ));
            }
            if let rossi::ast::Component::Machine(machine) = component {
                machines.insert(machine.name, (files.len(), machine.refines));
            }
        }
        files.push((input.path.clone(), body));
    }
    let mut parents = BTreeSet::new();
    for (name, (_, parent)) in &machines {
        let mut visited = BTreeSet::from([name.as_str()]);
        let mut ancestor = parent.as_deref();
        while let Some(parent) = ancestor {
            if !visited.insert(parent) {
                return Err(format!("cyclic refinement ancestry for {name}"));
            }
            let (_, next) = machines
                .get(parent)
                .ok_or_else(|| format!("missing abstract machine {parent} in repair sources"))?;
            parents.insert(parent);
            ancestor = next.as_deref();
        }
    }
    let leaves: Vec<_> = machines
        .iter()
        .filter(|(name, (_, parent))| parent.is_some() && !parents.contains(name.as_str()))
        .collect();
    if leaves.len() != 1 {
        return Err(format!(
            "expected one refinement leaf to repair, found {}",
            leaves.len()
        ));
    }
    let (leaf, (writable, _)) = leaves[0];
    let writable = *writable;
    if component_counts[writable] != 1 {
        return Err(format!(
            "refinement leaf {leaf} shares its source file with read-only components: {}",
            files[writable].0
        ));
    }

    // Gate reports identify their starting baseline. Older/verify reports may
    // omit it, but any baseline in the execution root still protects its pins.
    let mut baselines: BTreeSet<PathBuf> = inputs
        .iter()
        .filter(|input| {
            input.role == crate::gate::provenance::OTHER
                && Path::new(&input.path).ends_with("approvals/baseline.json")
        })
        .map(|input| PathBuf::from(&input.path))
        .collect();
    let local = std::env::current_dir()
        .map_err(|err| err.to_string())?
        .join("approvals/baseline.json");
    match std::fs::metadata(&local) {
        Ok(_) => {
            baselines.insert(local);
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("cannot inspect baseline {local:?}: {err}")),
    }
    let target = Path::new(&files[writable].0);
    let target_path = std::fs::canonicalize(target).map_err(|err| err.to_string())?;
    let target_metadata = std::fs::metadata(target).map_err(|err| err.to_string())?;
    for path in baselines {
        if !path.is_file() {
            return Err(format!("baseline is not a regular file: {path:?}"));
        }
        let baseline = crate::baseline::read(&path)?;
        let root = path
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| format!("baseline has no project root: {path:?}"))?;
        for pinned in baseline.sha256.keys() {
            let pinned = root.join(pinned);
            let resolved = std::fs::canonicalize(&pinned)
                .map_err(|err| format!("cannot resolve protected input {pinned:?}: {err}"))?;
            let metadata = std::fs::metadata(&pinned)
                .map_err(|err| format!("cannot inspect protected input {pinned:?}: {err}"))?;
            if resolved == target_path
                || (metadata.dev(), metadata.ino())
                    == (target_metadata.dev(), target_metadata.ino())
            {
                return Err(format!(
                    "refinement leaf is a pinned read-only input: {target:?}"
                ));
            }
        }
    }
    Ok(RepairSources { files, writable })
}

/// Render the packet. `Err` means the packet does not fit the budget, or the
/// report cannot be traced to its inputs — never a shortened packet.
pub fn render(report: &Value, budget: usize) -> Result<String, String> {
    render_for_candidate(report, budget, None)
}

/// An explicit candidate may assert the selected leaf, never authorize another
/// file or resolve an ambiguous refinement graph.
pub fn render_for_candidate(
    report: &Value,
    budget: usize,
    candidate: Option<&Path>,
) -> Result<String, String> {
    let stale = report::freshness(report);
    if !stale.is_empty() {
        return Err(format!(
            "the report is not traceable to the current inputs, so there is nothing honest to feed back: {}",
            stale.join("; ")
        ));
    }

    let groups = grouped(report);
    if groups.is_empty() {
        return Err(format!(
            "{} has no unproved obligation to quote in a repair packet (recorded result: {}); consult the report's run-level reasons",
            report["model_id"].as_str().unwrap_or("?"),
            report::result(report)["status"].as_str().unwrap_or("?"),
        ));
    }
    let sources = repair_sources(report)?;
    if let Some(candidate) = candidate {
        let actual = std::fs::canonicalize(candidate)
            .map_err(|err| format!("cannot resolve repair candidate {candidate:?}: {err}"))?;
        let selected = std::fs::canonicalize(&sources.files[sources.writable].0)
            .map_err(|err| format!("cannot resolve refinement leaf: {err}"))?;
        if actual != selected {
            return Err(format!(
                "repair candidate {candidate:?} does not match the unique refinement leaf {selected:?}"
            ));
        }
    }
    let sequents = sequents(report)?;
    let quoted = quoted_statuses(&groups);
    let round = PathBuf::from(ROUND_OUT);
    let reproduce = report::reproduce(report, &round);
    let rerun_gate = report::rerun_command(report::Operation::Gate, report, &round);
    let status = report::result(report)["status"].as_str().unwrap_or("?");

    let mut out = String::new();
    out.push_str("# 修复反馈包（本轮唯一输入）\n\n");

    out.push_str("## 1. 本轮判定\n\n");
    out.push_str(&format!(
        "- 判定：`{status}`（退出码 `{}`）\n- 义务总数：{}，未通过：{}\n- 复现：\n\n{}\n\n",
        match status {
            "PASS" | "ALL_DISCHARGED" => 0,
            "FAIL" | "CANDIDATE_COUNTEREXAMPLE" => 1,
            _ => 2,
        },
        report["po_total"],
        groups.values().map(Vec::len).sum::<usize>(),
        reproduce,
    ));

    out.push_str("## 2. 失败原因按类型归纳\n\n");
    out.push_str("| 状态 | 条数 | 义务 id | 工具原文 |\n|---|---|---|---|\n");
    for (status, ids) in &groups {
        let detail = report["obligations"]
            .as_array()
            .and_then(|rows| {
                rows.iter().find(|row| {
                    row["status"].as_str() == Some(status.as_str())
                        && row["detail"].as_str().is_some_and(|d| !d.is_empty())
                })
            })
            .and_then(|row| row["detail"].as_str())
            .unwrap_or("-");
        // Keep diagnostics in one table cell; the report retains raw streams.
        let detail = detail
            .replace('\\', "\\\\")
            .replace('|', "\\|")
            .replace(['\r', '\n'], " ");
        out.push_str(&format!(
            "| `{status}` | {} | {} | {detail} |\n",
            ids.len(),
            ids.join(", ")
        ));
    }
    out.push('\n');

    out.push_str(&format!(
        "## 3. 代表义务原文（每类 1 条，最多 {MAX_QUOTED_KINDS} 类；其余按上表只给 id）\n\n"
    ));
    for status in &quoted {
        let id = &groups[status][0];
        out.push_str(&format!("### `{id}` — `{status}`\n\n"));
        match sequents.get(id) {
            Some(po) => {
                out.push_str(&format!("来源：`{}`\n\n", po.source.bpo));
                out.push_str("假设：\n\n");
                for hypothesis in po.hypothesis_texts() {
                    out.push_str(&format!("- `{hypothesis}`\n"));
                }
                out.push_str("\n目标：\n\n");
                out.push_str(&format!("- `{}`\n", po.goal_text()));
            }
            None => out.push_str(
                "在报告钉住的 .bpo 里找不到这条义务 —— 清单与文本不一致，停止修复并报告 `MISSING`。\n",
            ),
        }
        out.push('\n');
    }
    if groups.len() > quoted.len() {
        out.push_str(&format!(
            "本轮未展开的类型：{}（条数见 §2）。需要它们的原文时，下一轮再取，不得挤掉已展开的。\n\n",
            groups
                .keys()
                .filter(|status| !quoted.contains(status))
                .map(|status| format!("`{status}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    out.push_str("## 4. 相关模型片段（本轮源文件，全文）\n\n");
    for (path, body) in &sources.files {
        out.push_str(&format!("### `{path}`\n\n```eventb\n{body}```\n\n"));
    }

    out.push_str("## 5. 只改这一处\n\n");
    out.push_str(&format!(
        "- 可写：`{}`\n",
        sources.files[sources.writable].0,
    ));
    out.push_str(&format!(
        "- 只读：{}\n",
        sources
            .files
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != sources.writable)
            .map(|(_, (path, _))| format!("`{path}`"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(
        "- 禁止顺带重构：重命名无关变量、调整无关格式、拆分无关事件、改注释、改无关不变量\n",
    );
    out.push_str("- 禁止改测试、schema、策略、基线；禁止扩大 F0\n\n");

    out.push_str("## 6. 修完后运行 Gate 验收\n\n```sh\n");
    out.push_str(&rerun_gate);
    out.push_str("\n./target/debug/intentower baseline\n```\n");

    let bytes = out.len();
    if bytes > budget {
        return Err(format!(
            "packet is {bytes} bytes, over the {budget} byte budget. do not truncate a proof obligation to fit: \
             narrow the model or split the round, and say so in the handoff"
        ));
    }
    Ok(out)
}

/// The byte count of the packet, for the budget check in `main`.
pub fn bytes_of(packet: &str) -> usize {
    packet.len()
}
