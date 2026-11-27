//! T27: `intentower verify` and `intentower gate`.
//!
//! Both re-run the POG and the solver over the model sources named by
//! `<模型目录>/models.json`; neither can be pointed at a previous report.
//! Exit codes: 0 PASS, 1 FAIL, 2 INCOMPLETE or tool/usage error.
//!
//! T32 adds `intentower baseline`: it compares the human-frozen
//! `approvals/baseline.json` against the working tree and exits 2 the moment a
//! protected input moves. It reads only; it never refreshes the baseline.
//!
//! T30 adds `intentower feedback`: it renders the one feedback packet a repair
//! round is allowed to receive — this round's failed obligations with their
//! real sequent text, the model fragment, the tool's own words — and refuses to
//! emit a packet over the approved 8 KB budget rather than truncating one.
//!
//! T28 adds `intentower report`: it reads a written report back and renders a
//! Markdown review summary. It runs nothing, so it can never authorize a PASS;
//! it exits 2 when the report is unreadable, inconsistent or STALE, and
//! otherwise echoes the verdict the report recorded.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Arg, Command};
use serde_json::json;

use intentower_cli::baseline;
use intentower_cli::feedback;
use intentower_cli::gate::policy::{self, Verdict};
use intentower_cli::gate::provenance::{self, Input};
use intentower_cli::report::{self, Operation};
use intentower_cli::solver::cvc5::DEFAULT_TIMEOUT;

mod gate_context;
mod output_paths;

fn run(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .arg(
            Arg::new("model_dir")
                .required(true)
                .value_name("MODEL_DIR")
                .help("model directory holding models.json and the .eventb sources"),
        )
        .arg(
            Arg::new("model_id")
                .long("model-id")
                .default_value("MODEL-001")
                .value_name("ID")
                .help("which entry of models.json to verify"),
        )
        .arg(
            Arg::new("out")
                .long("out")
                .required(name == "gate")
                .value_name("PATH")
                .help(if name == "gate" {
                    "report file"
                } else {
                    "output directory (default: artifacts/<model directory name>/)"
                }),
        )
        .arg(
            Arg::new("policy")
                .long("policy")
                .value_name("FILE")
                .help("policy file (gate defaults to the project root's pinned project.json)"),
        )
        .arg(
            Arg::new("timeout_secs")
                .long("timeout-secs")
                .value_name("N")
                .value_parser(clap::value_parser!(u64).range(1..))
                .help("deadline per tool call in seconds (default: 30; INTENTOWER_TIMEOUT_SECS when unset)"),
        )
}

/// Kept separate from `main` so `--help` and `--version` stay testable.
fn command() -> Command {
    Command::new("intentower")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Refine Downward. Verify Upward.")
        .arg_required_else_help(true)
        .subcommand(run(
            "verify",
            "Re-run the POG and SMT checks, write <out>/report.json",
        ))
        .subcommand(run(
            "gate",
            "Re-run the POG and SMT checks, write a report, exit 0 PASS / 1 FAIL / 2 INCOMPLETE",
        ))
        .subcommand(
            Command::new("report")
                .about("Render a written report as a Markdown review summary (display only, runs nothing)")
                .arg(
                    Arg::new("report_json")
                        .required(true)
                        .value_name("REPORT_JSON")
                        .help("a report.json written by verify or gate"),
                )
                .arg(
                    Arg::new("format")
                        .long("format")
                        .value_parser(["md"])
                        .default_value("md")
                        .help("output format (only md is implemented)"),
                )
                .arg(
                    Arg::new("out")
                        .long("out")
                        .required(true)
                        .value_name("PATH")
                        .help("Markdown file to write"),
                ),
        )
        .subcommand(
            Command::new("baseline")
                .about("Compare the human-frozen baseline against the working tree (read-only; exits 2 on any change)")
                .arg(
                    Arg::new("baseline")
                        .long("baseline")
                        .value_name("FILE")
                        .default_value("approvals/baseline.json")
                        .help("the frozen approval record, written by a human"),
                )
                .arg(
                    Arg::new("root")
                        .long("root")
                        .value_name("DIR")
                        .default_value(".")
                        .help("baseline paths are resolved against this directory"),
                ),
        )
        .subcommand(
            Command::new("feedback")
                .about("Render the repair feedback packet for one failed round (≤ 8 KB; exits 2 rather than truncating)")
                .arg(
                    Arg::new("report_json")
                        .required(true)
                        .value_name("REPORT_JSON")
                        .help("a report.json written by verify or gate, with a non-PASS verdict"),
                )
                .arg(
                    Arg::new("out")
                        .long("out")
                        .required(true)
                        .value_name("PATH")
                        .help("Markdown packet to write"),
                )
                .arg(
                    Arg::new("candidate")
                        .long("candidate")
                        .value_name("FILE")
                        .help("require this file to be the unique writable refinement leaf"),
                )
                .arg(
                    Arg::new("max_bytes")
                        .long("max-bytes")
                        .value_parser(clap::value_parser!(usize))
                        .default_value("8192")
                        .help("context budget for one feedback round"),
                ),
        )
        .subcommand(
            Command::new("escalate")
                .about("T34: map one report's failure categories to a prescribed next step (reads the report only; agent claims are not an input)")
                .arg(
                    Arg::new("next_step_only")
                        .long("next-step-only")
                        .action(clap::ArgAction::SetTrue)
                        .conflicts_with("out")
                        .help("print only the machine-readable next-step token after validating the report"),
                )
                .arg(
                    Arg::new("report_json")
                        .required(true)
                        .value_name("REPORT_JSON")
                        .help("a report.json written by verify or gate"),
                )
                .arg(
                    Arg::new("stop_reason")
                        .long("stop-reason")
                        .value_name("REASON")
                        .default_value("not_stopped")
                        .help("why the loop stopped: pass | verify_cap_exhausted | repair_cap_exhausted | pi_error | not_stopped"),
                )
                .arg(
                    Arg::new("verifications")
                        .long("verifications")
                        .value_parser(clap::value_parser!(usize))
                        .default_value("0")
                        .help("gate verifications the loop used"),
                )
                .arg(
                    Arg::new("repairs")
                        .long("repairs")
                        .value_parser(clap::value_parser!(usize))
                        .default_value("0")
                        .help("repair rounds the loop used"),
                )
                .arg(
                    Arg::new("out")
                        .long("out")
                        .value_name("PATH")
                        .help("Markdown file to write (default: print to stdout)"),
                ),
        )
}

/// T30: one round of repair gets exactly one input. A packet that does not fit
/// the budget is an error, never a shortened packet.
fn feedback_command(sub: &clap::ArgMatches) -> ExitCode {
    let path = PathBuf::from(sub.get_one::<String>("report_json").unwrap());
    let out = PathBuf::from(sub.get_one::<String>("out").unwrap());
    let budget = *sub.get_one::<usize>("max_bytes").unwrap();
    let value = match report::read(&path) {
        Ok(value) => value,
        Err(err) => return fail(err),
    };

    let candidate = sub.get_one::<String>("candidate").map(PathBuf::from);
    let packet = match feedback::render_for_candidate(&value, budget, candidate.as_deref()) {
        Ok(packet) => packet,
        Err(err) => return fail(err),
    };
    if let Err(err) = write_review_output(&path, &value, &out, &packet) {
        return fail(err);
    }
    println!(
        "PACKET {} bytes of {budget}: {} failed obligations, {} quoted in full",
        feedback::bytes_of(&packet),
        feedback::grouped(&value)
            .values()
            .map(Vec::len)
            .sum::<usize>(),
        feedback::grouped(&value).len().min(2),
    );
    println!("packet: {out:?}");
    ExitCode::SUCCESS
}

/// T34: the escalation path. The only inputs are the gate report and the loop
/// counters, so an agent talking about its own success cannot move a row.
fn escalate_command(sub: &clap::ArgMatches) -> ExitCode {
    let path = PathBuf::from(sub.get_one::<String>("report_json").unwrap());
    let stop_reason = sub.get_one::<String>("stop_reason").unwrap().clone();
    let verifications = *sub.get_one::<usize>("verifications").unwrap();
    let repairs = *sub.get_one::<usize>("repairs").unwrap();
    let value = match report::read(&path) {
        Ok(value) => value,
        Err(err) => return fail(err),
    };

    if sub.get_flag("next_step_only") {
        if report::operation(&value) != Some(Operation::Gate) {
            return fail(
                "the automated next step requires a report from a current Gate run; run intentower gate",
            );
        }
        println!(
            "{}",
            feedback::next_step(&value, &stop_reason, feedback::is_stale(&value))
        );
        return ExitCode::SUCCESS;
    }
    let record = feedback::escalation(&value, &stop_reason, verifications, repairs);
    if let Some(out) = sub.get_one::<String>("out") {
        let out = PathBuf::from(out);
        if let Err(err) = write_review_output(&path, &value, &out, &record) {
            return fail(err);
        }
        println!("escalation: {out:?}");
    } else {
        print!("{record}");
    }
    println!(
        "ESCALATE {} next={}",
        value["model_id"].as_str().unwrap_or("?"),
        feedback::next_step(&value, &stop_reason, feedback::is_stale(&value),)
    );
    ExitCode::SUCCESS
}

/// T32: the protected-input check. Run it before and after every refinement
/// round; a non-zero exit means a protected input moved and the round stops.
/// Nothing here writes, so the baseline cannot be refreshed by an agent.
fn baseline_command(sub: &clap::ArgMatches) -> ExitCode {
    let path = PathBuf::from(sub.get_one::<String>("baseline").unwrap());
    let root = PathBuf::from(sub.get_one::<String>("root").unwrap());
    let record = match baseline::read(&path) {
        Ok(record) => record,
        Err(err) => return fail(err),
    };

    let found = baseline::check(&root, &record);
    if found.is_empty() {
        println!(
            "BASELINE OK: {} hashes, {} model ids pinned",
            record.sha256.len(),
            record.model_ids.len()
        );
        return ExitCode::SUCCESS;
    }
    for violation in &found {
        println!("  - {violation}");
    }
    println!(
        "BASELINE CHANGED: {} protected inputs moved. stop the round; only a human may re-baseline.",
        found.len()
    );
    ExitCode::from(2)
}

fn fail(message: impl std::fmt::Display) -> ExitCode {
    eprintln!("intentower: {message}");
    ExitCode::from(2)
}

/// Derived text must not destroy either its report or the inputs it describes.
fn write_review_output(
    report_path: &std::path::Path,
    value: &serde_json::Value,
    out: &std::path::Path,
    contents: &str,
) -> Result<(), String> {
    let mut inputs = vec![report_path.to_path_buf()];
    inputs.extend(
        report::recorded(value)
            .into_iter()
            .map(|input| PathBuf::from(input.path)),
    );
    if let Some(directory) = value["artifact_directory"].as_str() {
        inputs.extend(output_paths::verify_artifacts(
            std::path::Path::new(directory),
            value["obligations"].as_array().unwrap().len(),
        ));
    }
    output_paths::check(&[out], &inputs)?;
    if let Some(parent) = out.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create {parent:?}: {err}"))?;
    }
    std::fs::write(out, contents).map_err(|err| format!("cannot write {out:?}: {err}"))
}

/// T28: display a past run. Nothing is re-checked except the input hashes,
/// and the summary is written even when it says STALE, so the reviewer sees
/// why the old verdict no longer applies.
fn report_command(sub: &clap::ArgMatches) -> ExitCode {
    let path = PathBuf::from(sub.get_one::<String>("report_json").unwrap());
    let out = PathBuf::from(sub.get_one::<String>("out").unwrap());
    let value = match report::read(&path) {
        Ok(value) => value,
        Err(err) => return fail(err),
    };

    let stale = report::freshness(&value);
    let summary = report::render_md(&value, &path, &stale);
    if let Err(err) = write_review_output(&path, &value, &out, &summary) {
        return fail(err);
    }

    let verdict = report::result(&value)["status"].as_str().unwrap();
    let not_proved = value["obligations"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|row| row["status"].as_str() != Some("SMT_DISCHARGED"))
                .count()
        })
        .unwrap_or(0);
    let origin = match report::operation(&value) {
        Some(Operation::Gate) => "gate",
        Some(Operation::Verify) => "verify",
        None => "historical result (operation unknown)",
    };
    println!(
        "{origin}: {verdict}, {} obligations, {not_proved} not proved",
        value["obligations"]
            .as_array()
            .map(|rows| rows.len())
            .unwrap_or(0)
    );
    for reason in &stale {
        println!("  - STALE: {reason}");
    }
    println!("summary: {out:?}");

    if !stale.is_empty() {
        return ExitCode::from(2);
    }
    match verdict {
        "PASS" | "ALL_DISCHARGED" => ExitCode::SUCCESS,
        "FAIL" | "CANDIDATE_COUNTEREXAMPLE" => ExitCode::from(1),
        _ => ExitCode::from(2),
    }
}

fn main() -> ExitCode {
    let matches = command().get_matches();
    let (name, sub) = matches.subcommand().expect("a subcommand");
    if name == "report" {
        return report_command(sub);
    }
    if name == "baseline" {
        return baseline_command(sub);
    }
    if name == "feedback" {
        return feedback_command(sub);
    }
    if name == "escalate" {
        return escalate_command(sub);
    }
    let model_dir = PathBuf::from(sub.get_one::<String>("model_dir").unwrap());
    let model_id = sub.get_one::<String>("model_id").unwrap().clone();
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(err) => return fail(format!("cannot determine project root: {err}")),
    };
    let policy_path = match sub.get_one::<String>("policy") {
        None if name == "gate" => Some(root.join("project.json")),
        None => None,
        Some(path) => {
            let path = PathBuf::from(path);
            if name != "gate" && !path.is_file() {
                return fail(format!("policy file not found: {path:?}"));
            }
            Some(path)
        }
    };
    // A report is evidence about one run, never an input. Accepting one would
    // let an old or edited JSON authorize a PASS.
    if model_dir.extension().is_some_and(|ext| ext == "json")
        && model_dir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            != Some("models.json".to_string())
    {
        return fail(format!(
            "{model_dir:?} looks like a report. `{name}` takes a model directory and re-runs \
             everything; a report is evidence about a past run, not an authorization"
        ));
    }
    if !model_dir.is_dir() {
        return fail(format!("model directory not found: {model_dir:?}"));
    }

    let operation = if name == "gate" {
        Operation::Gate
    } else {
        Operation::Verify
    };
    let report_path = match sub.get_one::<String>("out") {
        Some(path) if name == "gate" => PathBuf::from(path),
        Some(path) => PathBuf::from(path).join("report.json"),
        None => {
            let directory = match model_dir.canonicalize() {
                Ok(path) => path,
                Err(err) => {
                    return fail(format!(
                        "cannot resolve model directory {model_dir:?}: {err}"
                    ));
                }
            };
            let Some(model_name) = model_dir.file_name().or_else(|| directory.file_name()) else {
                return fail("model directory has no name for the default output; supply --out");
            };
            PathBuf::from("artifacts")
                .join(model_name)
                .join("report.json")
        }
    };

    let manifest_path = model_dir.join("models.json");
    match std::fs::metadata(&manifest_path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return fail(format!("manifest is not a regular file: {manifest_path:?}")),
        Err(err) => return fail(format!("{manifest_path:?}: {err}")),
    }
    let text = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(err) => return fail(format!("{manifest_path:?}: {err}")),
    };
    let manifest: BTreeMap<String, Vec<String>> = match serde_json::from_str(&text) {
        Ok(manifest) => manifest,
        Err(err) => return fail(format!("{manifest_path:?}: {err}")),
    };
    let manifest_input = Input {
        role: "other",
        path: manifest_path.to_string_lossy().to_string(),
        sha256: provenance::sha256(text.as_bytes()),
    };
    let Some(files) = manifest.get(&model_id) else {
        return fail(format!(
            "{model_id} is not in {manifest_path:?}; known ids: {}",
            manifest.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    };
    let sources: Vec<PathBuf> = files.iter().map(|source| model_dir.join(source)).collect();

    let failure_path = report::preflight_failure_path(&report_path);
    let mut input_paths = sources.clone();
    input_paths.push(manifest_path.clone());
    input_paths.extend(policy_path.iter().cloned());
    if name == "gate" {
        input_paths.push(root.join("approvals/baseline.json"));
    }
    let context = if name == "gate" {
        if let Err(err) = output_paths::check(
            &[report_path.as_path(), failure_path.as_path()],
            &input_paths,
        ) {
            return fail(err);
        }
        let starting = match gate_context::StartingBaseline::capture(&root) {
            Ok(starting) => starting,
            Err(err) => {
                return fail(format!(
                    "{err}; diagnostic not written: baseline protection boundary unavailable"
                ));
            }
        };
        input_paths.extend(starting.protected_paths());
        if let Err(err) = output_paths::check(
            &[report_path.as_path(), failure_path.as_path()],
            &input_paths,
        ) {
            return fail(err);
        }
        let selection = gate_context::ModelSelection {
            id: &model_id,
            directory: &model_dir,
            files,
        };
        match starting.prepare(policy_path.as_deref().unwrap(), selection) {
            Ok(context) => Some(context),
            Err(err) => {
                let failure = json!({
                    "artifact_type":"gate_preflight_failure", "format_version":1,
                    "operation":name, "model_id":model_id, "model_dir":model_dir,
                    "verification_report":report_path, "verification_started":false,
                    "baseline_path":root.join("approvals/baseline.json"), "policy_path":policy_path,
                    "error":{"message":err},
                });
                if let Err(conflict) = output_paths::check(
                    &[report_path.as_path(), failure_path.as_path()],
                    &input_paths,
                ) {
                    return fail(format!("{err}; {conflict}"));
                }
                return match report::write_preflight_failure(&report_path, &failure) {
                    Ok(path) => fail(format!(
                        "{err}; verification did not start; preflight failure: {path:?}"
                    )),
                    Err(write_error) => fail(format!(
                        "{err}; cannot write preflight failure alongside {report_path:?}: {write_error}"
                    )),
                };
            }
        }
    } else {
        None
    };
    let check_outputs = || {
        output_paths::check(
            &[report_path.as_path(), failure_path.as_path()],
            &input_paths,
        )
    };
    if let Err(error) = check_outputs() {
        return fail(error);
    }

    let timeout_secs = match sub.get_one::<u64>("timeout_secs") {
        Some(secs) => *secs,
        None => match std::env::var("INTENTOWER_TIMEOUT_SECS") {
            Ok(value) => match value.parse::<u64>() {
                Ok(secs) => secs,
                Err(_) => {
                    return fail(format!(
                        "INTENTOWER_TIMEOUT_SECS is not a positive integer: {value}"
                    ));
                }
            },
            Err(std::env::VarError::NotPresent) => DEFAULT_TIMEOUT.as_secs(),
            Err(err) => return fail(format!("INTENTOWER_TIMEOUT_SECS: {err}")),
        },
    };
    let timeout = Duration::from_secs(timeout_secs);
    if timeout.is_zero() || Instant::now().checked_add(timeout).is_none() {
        return fail("timeout must be positive and representable by the monotonic clock");
    }

    // Versions are prerequisites, not values to guess after a failed build.
    let cvc5 = std::env::var("INTENTOWER_CVC5").unwrap_or_else(|_| "cvc5".to_string());
    let mut tools = json!({});
    for (tool, bin) in [("rossi", "rossi"), ("cvc5", cvc5.as_str())] {
        let expected = context
            .as_ref()
            .map(|context| context.expected_versions[tool].as_str());
        match report::version_matching(bin, timeout, expected) {
            Ok(version) => tools[tool] = json!(version),
            Err(err) => {
                if let Err(conflict) = check_outputs() {
                    return fail(format!("{err}; {conflict}"));
                }
                let failure = json!({
                    "artifact_type": "tool_preflight_failure",
                    "format_version": 1,
                    "operation": name,
                    "model_id": model_id,
                    "model_dir": model_dir,
                    "verification_report": report_path,
                    "verification_started": false,
                    "tool": tool,
                    "versions_observed": tools,
                    "expected_tool_versions": context.as_ref().map(|context| &context.expected_versions),
                    "error": err.diagnostic(),
                });
                return match report::write_preflight_failure(&report_path, &failure) {
                    Ok(path) => fail(format!(
                        "{err}; verification did not start; preflight failure: {path:?}"
                    )),
                    Err(write_error) => fail(format!(
                        "{err}; cannot write preflight failure alongside {report_path:?}: {write_error}"
                    )),
                };
            }
        }
    }

    let work = report_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."))
        .join("pog");
    let mut decision = if name == "verify" {
        policy::verify_with(
            &sources,
            &model_id.to_lowercase(),
            &root.join(work),
            policy_path.as_deref(),
            timeout,
        )
    } else {
        policy::run_with(&sources, &model_id.to_lowercase(), &work, None, timeout)
    };
    let decision = match &context {
        Some(context) => context.finish(decision, manifest_input),
        None => {
            // Standalone verify also selects sources from this manifest. Keep
            // its location for report replay, without requiring a Gate baseline.
            decision.inputs.push(manifest_input);
            decision
        }
    };
    // POG artifacts only exist after verification. Protect these actual
    // inputs too: neither writer may invalidate the evidence it publishes.
    input_paths.extend(
        decision
            .inputs
            .iter()
            .map(|input| PathBuf::from(&input.path)),
    );
    if let Some(directory) = &decision.artifact_directory {
        input_paths.extend(output_paths::verify_artifacts(
            directory,
            decision.outcomes.len(),
        ));
    }
    if let Err(error) = output_paths::check(
        &[report_path.as_path(), failure_path.as_path()],
        &input_paths,
    ) {
        return fail(error);
    }
    if name == "gate"
        && decision
            .inventory_issues
            .iter()
            .any(|issue| issue.code == "DUPLICATE_PO")
    {
        let mut failure = report::inventory_failure(&model_id, &decision, tools);
        failure["model_dir"] = json!(model_dir);
        failure["verification_report"] = json!(report_path);
        return match report::write_preflight_failure(&report_path, &failure) {
            Ok(path) => fail(format!(
                "DUPLICATE_PO: invalid inventory; previous verification report preserved; failure diagnostic: {path:?}"
            )),
            Err(err) => fail(format!(
                "DUPLICATE_PO: cannot write inventory failure diagnostic: {err}; previous verification report preserved"
            )),
        };
    }
    let report = report::build(operation, &model_id, &decision, tools);
    if let Err(err) = report::validate(&report) {
        let failure = json!({
            "artifact_type": "report_format_failure",
            "format_version": 1,
            "operation": name,
            "verification_started": true,
            "validation_error": err,
            "rejected_report": report,
        });
        return match report::write_preflight_failure(&report_path, &failure) {
            Ok(path) => fail(format!(
                "invalid verification report: {err}; previous report preserved; diagnostic: {path:?}"
            )),
            Err(write_err) => fail(format!(
                "invalid verification report: {err}; cannot write diagnostic: {write_err}; previous report preserved"
            )),
        };
    }
    if let Err(err) = report::write(&report_path, &report) {
        return fail(format!(
            "cannot write verification report {report_path:?}: {err}"
        ));
    }

    if name == "verify" {
        println!(
            "verify {}: {} obligations, counts {:?}, report {report_path:?}",
            report::result(&report)["status"].as_str().unwrap(),
            decision.outcomes.len(),
            decision.counts,
        );
    } else {
        println!(
            "{} {} obligations, inputs {}",
            decision.verdict.as_str(),
            decision.outcomes.len(),
            decision.inputs.len()
        );
        for reason in &decision.reasons {
            println!("  - {reason}");
        }
        println!("report: {report_path:?}");
    }

    match decision.verdict {
        Verdict::Pass => ExitCode::SUCCESS,
        Verdict::Fail => ExitCode::from(1),
        Verdict::Incomplete => ExitCode::from(2),
    }
}

#[cfg(test)]
mod tests {
    use super::command;
    use clap::error::ErrorKind;

    #[test]
    fn help_and_version_are_handled_by_clap() {
        let kinds = [
            ("--help", ErrorKind::DisplayHelp),
            ("--version", ErrorKind::DisplayVersion),
        ];
        for (flag, kind) in kinds {
            let err = command()
                .try_get_matches_from(["intentower", flag])
                .expect_err("{flag} must not parse as a successful run");
            assert_eq!(err.kind(), kind, "{flag}");
        }
    }

    #[test]
    fn both_subcommands_require_a_model_dir_and_only_gate_requires_an_out() {
        for name in ["verify", "gate"] {
            let cases = [
                (vec!["intentower", name], ErrorKind::MissingRequiredArgument),
                (
                    vec!["intentower", name, "models/counter", "--out"],
                    ErrorKind::InvalidValue,
                ),
            ];
            for (args, kind) in cases {
                let err = command()
                    .try_get_matches_from(&args)
                    .expect_err("{args:?} must not parse");
                assert_eq!(err.kind(), kind, "{args:?}");
            }
            command()
                .try_get_matches_from([
                    "intentower",
                    name,
                    "models/counter",
                    "--out",
                    "artifacts/counter",
                ])
                .expect("{name} with a model dir and --out must parse");
        }
        assert!(
            command()
                .try_get_matches_from(["intentower", "verify", "models/counter"])
                .is_ok()
        );
        assert_eq!(
            command()
                .try_get_matches_from(["intentower", "gate", "models/counter"])
                .unwrap_err()
                .kind(),
            ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn report_takes_a_report_and_an_out_and_only_writes_markdown() {
        for (args, kind) in [
            (
                vec!["intentower", "report"],
                ErrorKind::MissingRequiredArgument,
            ),
            (
                vec!["intentower", "report", "report.json"],
                ErrorKind::MissingRequiredArgument,
            ),
            (
                vec!["intentower", "report", "report.json", "--out"],
                ErrorKind::InvalidValue,
            ),
        ] {
            let err = command()
                .try_get_matches_from(&args)
                .expect_err("{args:?} must not parse");
            assert_eq!(err.kind(), kind, "{args:?}");
        }
        command()
            .try_get_matches_from([
                "intentower",
                "report",
                "artifacts/counter/report.json",
                "--format",
                "md",
                "--out",
                "artifacts/counter/summary.md",
            ])
            .expect("report with a report path and --out must parse");
        // No format other than md exists, so asking for one is an error rather
        // than a silently different output.
        let err = command()
            .try_get_matches_from([
                "intentower",
                "report",
                "artifacts/counter/report.json",
                "--format",
                "json",
                "--out",
                "summary.md",
            ])
            .expect_err("--format json must not parse");
        assert_eq!(err.kind(), ErrorKind::InvalidValue);
    }
}
