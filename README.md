# Intentower · 意浮图

**Refine Downward. Verify Upward.**

> **Status:** v0.1.0 source prototype for Event-B model verification and bounded agent refinement. The CLI, Gate, negative tests and research records are implemented. Model proofs, source-code tests and human Intent review remain distinct forms of evidence; this prototype does not establish full source-code correctness or general research success.

Intentower is an **intent-driven, verification-assisted software engineering toolchain** for coding agents. It aims to help humans guide software projects through a hierarchy of increasingly concrete specifications, while tools provide evidence that each refinement preserves the intended behavior.

**中文简介：** 意浮图让人类仅审阅 INT，由 Coding Agent 展开并核验 SPEC、模型和实现。展开时遇到需要明确的选择，Agent 展示选项与影响，由人类裁定后回填 INT，再继续；工具提供自下而上的证据。目标是降低理解、审查和维护 AI 生成软件的认知负担。

The name combines **intent** with **tower**: a small, understandable top level supported by larger, more detailed levels below.

## The problem

Coding agents can write far more code than a human can carefully review. Passing tests alone does not establish that the agent understood the original intent. Intentower explores a workflow in which a human can inspect concise behavioral commitments and the evidence supporting them, and drill down only where needed.

The central distinction is:

- **Intent:** What the human actually wants and what must never change without approval.
- **Specification:** Explicit, reviewable behavioral obligations and assumptions.
- **Refinement:** A lower-level model introduces detail while maintaining a formally defined relationship to the higher-level model.
- **Implementation:** Executable code that must eventually be linked to the specification by appropriate evidence.
- **Evidence:** Real tool outputs, proofs or checks, test results, provenance and known gaps.

A checked Event-B model is **not** automatically a proof that separately written Rust, Python or C++ code implements that model.

## Approach

```text
Human reviews Intent and resolves open choices
                   |
                   v
 Agent drafts Spec and an independent reviewer
 checks it against scenarios derived from Intent
                   |
                   v
      Event-B models M0 -> M1 -> ...
                   |
                   v
       Rossi: parse / check / POG
                   |
                   v
        Typed proof obligations
                   |
                   v
    Intentower: restricted SMT encoding
                   |
                   v
           cvc5: SMT solving
                   |
                   v
 Evidence report + strict acceptance gate
                   |
    unresolved choices -> human -> Intent
```

**Design principles:**

1. Human-approved Intent is authoritative. Agents derive and technically review Specs and models; unresolved consequential choices return to the human and are recorded in Intent before dependent work continues. Humans do not separately approve derived artifacts.
2. Refine in small, reviewable steps; preserve traceability between levels.
3. Use existing verification infrastructure before building new infrastructure.
4. Treat `unknown`, `timeout`, `unsupported`, missing and stale evidence as **not proved**.
5. Report the precise scope of each guarantee. Never equate passing tests or model proofs with full source-code correctness.
6. Prefer independent, machine-executed evidence to an agent's confidence statement.

Human content review and operational approval are separate. Baseline pinning still requires the agent to display complete commands and the concrete diff, obtain explicit human approval, then execute. Historical signatures are retained; technical review does not prove that natural-language Intent was captured correctly. See `AGENTS.md` §3.

## Phase 1: scope and evidence

The execution plan has six milestones. The links below identify their evidence and limits; they are not a blanket verification badge.

| Stage | Goal | Exit evidence |
| --- | --- | --- |
| **P0 — Foundation** | Intent, Spec and task rules. | [INT-001](docs/INT-001.md), [SPEC-001](docs/SPEC-001.md), [AGENTS.md](AGENTS.md). |
| **P1 — Tool feasibility** | Rossi typed PO access and native cvc5 execution. | [Environment/provenance record](docs/tooling-versions.md); current versions are recorded by T41 below. |
| **P2 — SMT prototype** | Typed F0 encoding based on Boolean logic and quantifier-free linear integer arithmetic. | Positive/negative models in [the quick start](#getting-started-v010-source-prototype); unsupported nodes remain explicit. |
| **P3 — Evidence gate** | Current PO inventory, input hashes, statuses and strict report delivery. | [Gate Intent](docs/INT-003.md), [Gate Spec](docs/SPEC-003.md), [latest implementation review/fixes](tasks/REVIEW-P2-SEQUENCE-results.json). |
| **P4 — Agent loop** | Pi → Gate → bounded feedback/repair. | [Historical experiments](evidence/experiments/README.md), including one seeded repair through the feedback packet; this is not a general synthesis success rate. |
| **P5 — Dogfooding** | Model and review the Gate; compare two small workflows. | [Semantic review](evidence/examples/gate-review.md), [T40 evaluation](docs/evaluation.md). Model proofs do not prove the Rust implementation. |

The detailed execution plan contains **T01–T41** and explicit phase gates. Keep `Intentower_Phase1_Research_Development_Plan.md` available to the executing agent; it is the source for task IDs, dependencies, expected artifacts and acceptance criteria.

**Out of scope for Phase 1:** a new general-purpose language, a full Event-B prover, GUI/web platform, arbitrary Event-B mathematical support, proof of arbitrary source code, and a new multi-agent orchestration framework.

## Runtime and workflow tools

| Tool | Role | Phase 1 stance |
| --- | --- | --- |
| [Pi](https://pi.dev/) | Coding agent and tool execution | Used for the P4 agent experiments; required for live Pi runs, not the CLI smoke examples. |
| [Strata](https://github.com/Niko1221/Strata) | Local model serving for Pi | Backend used in the recorded P4 runs; a live provider/model must be configured separately. |
| [Rossi](https://github.com/eventb-rossi/rossi) | Event-B parser, checker, proof-obligation generation and stored-proof checking | Prefer its typed interfaces and existing CLI. It does **not** generally search for new proofs. |
| [cvc5](https://cvc5.github.io/docs/latest/) | SMT solver | Prove supported, faithfully encoded obligations by checking the negated goal for unsatisfiability. |
| [Rodin](https://www.event-b.org/) / [ProB](https://prob.hhu.de/) | Independent reference / model checking | Optional for cross-checking and counterexamples; not required as Phase 1 runtime dependencies. |
| Codex | Independent high-risk reviews | Use at phase gates and on semantics/security-sensitive changes, not on every small task. |

SMT is the **method** (Satisfiability Modulo Theories); cvc5 is a **concrete solver**. The Event-B → SMT translation is a trust-sensitive component, not just text replacement.

## Getting started: v0.1.0 source prototype

Run from the repository root on Linux with a Unix Rust toolchain supporting edition 2024, native `rossi` and `cvc5` binaries on PATH, and GNU `timeout`. Bash and Python 3 are needed for the refinement script; Python 3 with `jsonschema` is also needed for the schema checker and full test suite. The offline build assumes the dependencies in `Cargo.lock` are already cached. Provision missing dependencies separately; the commands below do not install or upgrade tools.

Gate matches the complete first version line against the baselined [project.json](project.json): `rossi 0.2.3` and `cvc5 1.4.2 [git 282d5e0 on branch HEAD]`. A different build string is rejected even if the numeric version matches. The native Rossi CLI was built from its `rossi-cli` package; the `rossi` library crate and Python cvc5 bindings alone do not provide these executables. [Tooling provenance](docs/tooling-versions.md) records the original setup; [T41 command evidence](evidence/examples/P5-T41-commands.json) records this reproduction environment.

Build and run a positive model, then inspect its report:

```sh
cargo build --locked --offline
./target/debug/intentower --version
./target/debug/intentower --help
timeout 5s rossi --version
timeout 5s cvc5 --version
./target/debug/intentower baseline
./target/debug/intentower gate models/counter --model-id MODEL-004 --timeout-secs 5 --out artifacts/refine/T41-demo/pass/report.json
python3 scripts/validate-report.py --expect valid artifacts/refine/T41-demo/pass/report.json
./target/debug/intentower report artifacts/refine/T41-demo/pass/report.json --format md --out artifacts/refine/T41-demo/pass/summary.md
```

T41 reproduced `intentower 0.1.0`, `BASELINE OK: 9 hashes, 5 model ids pinned`, and MODEL-004 `PASS` with 6/6 `SMT_DISCHARGED` (exit 0). Outputs are scratch files under the ignored `artifacts/refine/` directory; [the reproduction manifest](evidence/examples/P5-T41-reproduction-manifest.json) indexes archived reports, PO artifacts and raw command output. Fresh runs regenerate POs and solver results; elapsed times, artifact paths and hashes of generated artifacts may differ.

Exercise both non-success verdicts. Run these separately if your shell stops on nonzero exits:

```sh
# Expected exit 1: FAIL, 20 POs (18 discharged, 1 NOT_DISCHARGED, 1 UNSUPPORTED).
./target/debug/intentower gate models/counter --model-id MODEL-002 --timeout-secs 5 --out artifacts/refine/T41-demo/fail/report.json
# Expected exit 2: INCOMPLETE, 20 POs (19 discharged, 1 UNSUPPORTED).
./target/debug/intentower gate models/counter --model-id MODEL-001 --timeout-secs 5 --out artifacts/refine/T41-demo/incomplete/report.json
```

The unsupported obligation is `m0::sub/act1/FIS`, whose existential goal is outside F0. In a valid current context, a candidate counterexample takes precedence over undecided obligations, hence MODEL-002 is FAIL. Failed baseline/version checks, invalid evidence or duplicate identity instead cause exit 2.

Reproduce the Gate's own **Event-B counting models**, then exercise the diagnostic commands:

```sh
./target/debug/intentower gate models/gate --model-id MODEL-007 --timeout-secs 5 --out artifacts/refine/T41-demo/m0/report.json
./target/debug/intentower gate models/gate --model-id MODEL-008 --timeout-secs 5 --out artifacts/refine/T41-demo/m1/report.json
./target/debug/intentower verify models/counter --model-id MODEL-004 --timeout-secs 5 --out artifacts/refine/T41-demo/verify
./target/debug/intentower feedback artifacts/refine/T41-demo/fail/report.json --max-bytes 8192 --out artifacts/refine/T41-demo/fail/packet.md
./target/debug/intentower escalate artifacts/refine/T41-demo/fail/report.json --next-step-only
```

T41 reproduced M0 96/96 and the M0+M1 project 270/270 discharged; the latter includes parent obligations. `verify` reproduced 6/6. Feedback produced a packet within 8192 bytes; escalation returned `EXPERT_OR_SHRINK` because the failed model also contains an unsupported obligation. Successful feedback/escalation exits mean the diagnostic operation succeeded, not that the model passed.

| Command | Current behavior |
| --- | --- |
| `gate` | Rebuild/reverify the selected model. Check the baseline, pinned policy and exact tool versions before proof, then recheck the bound context and inputs before delivery. Uses the current working directory as project root. |
| `verify` | Check the selected model's proof obligations. The default output directory is `artifacts/<model directory name>/`. Use `--out` to select another directory. The report identifies this run's ordered PO list, SMT inputs and tool logs through its artifact directory. |
| `report` | Strictly read a historical report, recheck input freshness and render Markdown without POG or SMT. A valid fresh report echoes its recorded 0/1/2 verdict; stale/invalid input exits 2. It cannot authorize a current PASS. |
| `baseline` | Read-only hash and model-mapping comparison; 0 if unchanged, 2 on mismatch/error. No automatic refresh. |
| `feedback` | Render one bounded packet from a non-PASS report with usable current refinement evidence; fail rather than truncate an oversized packet. |
| `escalate` | Classify failures and explain the next step. `--next-step-only` requires an identifiable Gate report and prints one token for scripts. `--out` writes Markdown. |

`doctor` and `po` are not implemented. Tool-call deadlines use `--timeout-secs`, then `INTENTOWER_TIMEOUT_SECS`, then 30 seconds by default; `INTENTOWER_CVC5` selects the solver executable. Gate still requires the selected solver's version to match policy. See each subcommand's `--help` for flags.

For a no-LLM orchestration smoke run against an existing model, the current script requires a `pi` executable on PATH even with `DRY_RUN=1`. In this mode it checks for that executable but does not call Pi or its provider:

```sh
DRY_RUN=1 ALLOW_EXISTING_M1=1 bash scripts/run-refinement.sh models/counter MODEL-004 models/counter/counter_machine.eventb
```

This verifies the existing model and records `dry_run: true`; it does not synthesize or repair a model. A live Pi run requires its configured provider and an explicitly assigned candidate task. The loop caps orchestrated verifications at 3 and repairs at 2, with 8192-byte feedback; only a `REPAIR_ROUND` classification continues model repair. Toolchain/expert stop categories upgrade immediately. These caps do not count agent self-checks inside a turn; see the historical [P4 experiment conditions](evidence/experiments/README.md).

To rerun source-code checks after building:

```sh
cargo test --locked --offline
python3 -m unittest discover -s tests -p 'test_*.py' -v
```

The last full implementation check at `25838eb` passed **210 Rust tests and 97 Python tests**, with independent review records and raw logs in [the P2 handoff](tasks/REVIEW-P2-SEQUENCE-results.json). T41 reruns the quick-start commands and checks documentation; it does not count those historical suites as a new test run or a source-code proof.

## Evidence and acceptance

Intentower records all inventoried obligations, including unsupported ones. Gate compares the components declared by the selected sources with the emitted PO files, including files for zero-obligation components. Acceptance also requires a valid baseline and pinned policy, matching tool versions, a successful build, a complete nonempty inventory, every obligation discharged, and current inputs.

Gate writes its verdict in `gate.status` (schema 1.0). Standalone verification writes `operation: "verify"` and `verification.status` (schema 1.1), with values `ALL_DISCHARGED`, `CANDIDATE_COUNTEREXAMPLE` or `INCOMPLETE`. Historical 1.0 reports from either command remain readable. The reader identifies Gate by its recorded baseline, model manifest and policy inputs; when that evidence is missing, the summary labels the command unknown. [Report schema](schemas/report.schema.json)

An obligation may be reported as `SMT_DISCHARGED`, `NOT_DISCHARGED`, `UNKNOWN`, `TIMEOUT`, `UNSUPPORTED`, `TOOL_ERROR`, `STALE`, or `MISSING`. A `sat` result for the negated PO is initially a **candidate counterexample**, not an automatically validated Event-B trace. `SMT_DISCHARGED` is **not** a Lean-kernel-checked proof certificate.

The acceptance gate must re-run verification on **current** source inputs; it cannot trust an editable historical JSON report as authorization to pass. Agents may revise derived Specs and high-level models within an explicitly scoped task under approved Intent and the required technical review. Unresolved choices return to the human and are recorded in Intent. Approval-record and baseline writes require explicit authorization of the displayed operation; model edits do not automatically refresh pins. Simple hash checks are workflow safeguards, **not** isolation against a malicious local process.

Preflight failures preserve an old formal report and, when writable, produce `<report>.error.json`. Duplicate PO IDs and IDs outside the frozen report format also exit 2 and preserve original observations in separate failure diagnostics; these files are not formal verification reports. Always inspect the current command's exit and diagnostic rather than treating an existing PASS file as this run's result. Report producers and text consumers reject output paths aliasing their known inputs, including symlinks and hardlinks.

Rossi 0.2.3 cannot independently load same-name PO occurrences within one file. Such a typed project is not solved; the enumerated occurrences remain explicit `TOOL_ERROR` entries in the failure diagnostic. IDs outside schema 1.0 (for example Unicode PO labels) are retained without renaming, but cannot be published as formal reports.

## Repository layout

```text
intentower/
├── README.md
├── AGENTS.md
├── Intentower_Phase1_Research_Development_Plan.md
├── project.json
├── docs/                  # INT-*, SPEC-*, methodology, decisions
├── tasks/                 # Small bounded tasks and handoffs
├── models/                # Event-B reference models and refinements
├── crates/intentower-cli/ # Rust CLI, typed SMT adapter and Gate
├── schemas/               # Machine-readable evidence schema
├── tests/fixtures/        # Positive, negative, and fault-injection inputs
├── evidence/              # Reproducible evidence and experiment reports
├── approvals/             # Approval history and frozen baseline
└── artifacts/             # Generated scratch output; normally untracked
```

Generated reports name source/PO/policy inputs by hash. Keep their referenced artifacts when inspecting freshness; a moved or missing artifact makes an old report stale. Committed evidence is a historical record, not an authorization to skip current verification.

## Working with coding agents

`AGENTS.md` defines task size, protected files, the repair limit, evidence rules and required handoff fields. Pi + Strata should execute **one independently testable task at a time**, normally with no more than three production files modified. After two unsuccessful repairs, stop and ask for review instead of widening the task or weakening its contract.

**Human review focuses on:** approved intent and behavior, new assumptions, changes to cross-level semantics, incomplete proof obligations, and unverified risks. Source diffs remain available for drilling down; they are not replaced by a misleading universal “verified” badge.

## Research status and limitations

The [Gate semantic review](evidence/examples/P5-T39-gate-review.md) distinguishes the proved counting models from runtime behavior. PO identity-to-count correspondence, duplicate-diagnostic delivery and complete STALE rewriting are supported by tests/review rather than proofs of the Rust code. The subsequent [P1](tasks/REVIEW-P1-SOLVER-TEMP-results.json) and [P2](tasks/REVIEW-P2-SEQUENCE-results.json) fixes add temporary-file isolation, output/report guards and failure routing. Earlier experiment documents retain their original findings, including T40's then-unfixed RR-01 temporary-file collision; its production fix is recorded by the later P1 task, without rewriting T40 outcomes.

The P4 records include three main open-book passes and one separately conditioned seeded feedback repair. The three-verification budget counted Gate calls by the orchestrator. The P4 review recorded three additional Agent self-checks in the seeded run. [P4 review, §4.3](approvals/P4-GATE.md)

These runs do not establish general closed-book synthesis. [T40](docs/evaluation.md) records two microchanges per workflow, four human self-reported reading times and a common audit; its Codex participants are not Pi/Strata performance measurements. Small samples, fixed reading order and feedback effects prevent statistical, causal or general cognitive-cost claims.

The [Phase 1 closeout](docs/phase1-closeout.md) maps delivered evidence to the original acceptance criteria and leaves overall MVP success unestablished. Follow-up [C-01](evidence/experiments/C-01/result.md) and [C-01 v2](evidence/experiments/C-01-v2/result.md) comprehension observations recorded 7/10 and 9/10 fully satisfied content items; neither met its predefined 10/10 condition. One experienced reader, permitted rereading, prior feedback and differences in the instruments limit interpretation; the score difference is not an improvement estimate.

[C-02](evidence/experiments/C-02/result.md) measured 105 current Gate invocations across five fixed workloads: 63 PASS, 21 expected FAIL and 21 expected INCOMPLETE. For the 270-PO Gate refinement model, the 20 subsequent repetitions had a complete-command P95 of 4.261 seconds. These are observations on one host with the current debug build and uncontrolled caches/load, not cold-start measurements, a general performance guarantee, or LLM/human workflow costs. Expected-outcome agreement includes the deliberately non-PASS workloads.

Further limits:

- F0 is a restricted typed subset, not complete Event-B or complete QF_LIA coverage. Quantifiers, general sets/relations and other unsupported expressions remain undecided; see [SPEC-001](docs/SPEC-001.md).
- Contradictory hypotheses can make a PO discharge vacuously. The main pipeline reports `ASSUMPTION_CONSISTENCY_NOT_ESTABLISHED`; supplementary premise/witness checks in selected experiments do not establish global consistency or reachability.
- `eventb_model_smt_checked` records conservative solver-attempt evidence, not proof. Encoding-only rejection is false; tool errors may also leave it false even if a process started. `implementation_formally_verified` remains false.
- Trust still includes Rossi parsing/POG, the typed encoder, cvc5, runtime classification and filesystem operations. Hash/freshness checks are workflow safeguards, not atomic snapshots or isolation from a hostile local process. Linux/GNU timeout behavior is tested; cross-platform equivalence is not established.
- The repository provides a reproducible source prototype and bounded experimental evidence, not a declaration that every Phase 1 research question or the overall MVP-success criterion has been satisfied. Licensing is [MIT](LICENSE); no public release operation is performed by these reproduction commands.

## Phase 2 candidates (not implemented or approved commitments)

| Candidate | Gap to address before claiming the capability |
| --- | --- |
| Code verification | Establish an explicit model-to-implementation relation and appropriate proof obligations; existing model POs and code tests do not supply it. |
| More SMT semantics | Extend the typed subset in bounded tasks with positive/negative semantic checks and recorded Intent decisions where scope changes. |
| Proof caching | Specify cache identity, input/version binding and invalidation before reusing evidence; historical reports currently cannot authorize PASS. |
| Pi Extension | Package the existing CLI/feedback workflow for Pi after defining its boundary and authorization behavior. |
| Visual review | Present Intent, refinement, PO traceability and limits without turning partial evidence into a universal verified badge. |

## References

- [Event-B / Rodin](https://www.event-b.org/) — refinement and proof obligations.
- [Rossi](https://github.com/eventb-rossi/rossi) — Event-B frontend, POG and stored-proof checking.
- [Rossi Event-B agent skill](https://github.com/eventb-rossi/eventb-skill) — existing agent-oriented modeling workflows.
- [cvc5 documentation](https://cvc5.github.io/docs/latest/) — SMT solving and SMT-LIB.
- [Pi](https://pi.dev/) and [Strata](https://github.com/Niko1221/Strata) — intended local coding-agent workflow.
