//! T19: cvc5 subprocess adapter.
//!
//! The solver is invoked as an argument array (never through a shell), its
//! output is captured to files, and the timeout is ours: an external deadline
//! kills the child. cvc5's own `--tlimit` is unusable in this build (it aborts
//! with SIGABRT, see docs/cvc5-smoke.md), so timing out is the adapter's job.

use std::ffi::OsString;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::Outcome;

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Distinguish calls within this process. Filesystem exclusivity, not PID or
/// this counter, protects calls from different PID namespaces sharing TMPDIR.
static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub struct Cvc5 {
    pub bin: PathBuf,
    pub timeout: Duration,
}

impl Cvc5 {
    /// `INTENTOWER_CVC5` selects the binary (default `cvc5` from PATH),
    /// `INTENTOWER_TIMEOUT_SECS` the deadline. A malformed override fails.
    pub fn from_env() -> Cvc5 {
        let bin = match std::env::var("INTENTOWER_CVC5") {
            Ok(value) => PathBuf::from(value),
            Err(_) => PathBuf::from("cvc5"),
        };
        let timeout = match std::env::var("INTENTOWER_TIMEOUT_SECS") {
            Ok(value) => {
                let secs: u64 = value
                    .parse()
                    .unwrap_or_else(|_| panic!("INTENTOWER_TIMEOUT_SECS is not a number: {value}"));
                Duration::from_secs(secs)
            }
            Err(_) => DEFAULT_TIMEOUT,
        };
        Cvc5 { bin, timeout }
    }

    /// Run one SMT-LIB script and report the solver's own verdict.
    ///
    /// `label` is diagnostic text, never part of a filesystem name.
    pub fn check_sat(&self, label: &str, script: &str) -> Outcome {
        self.check_sat_with_artifact(label, script, None)
    }

    pub(crate) fn check_sat_with_artifact(
        &self,
        label: &str,
        script: &str,
        retained_path: Option<&Path>,
    ) -> Outcome {
        // Preserve the submitted bytes independently of the private working
        // copy that the solver receives and this call must clean up.
        if let Some(path) = retained_path
            && let Err(err) = write_script(path, script)
        {
            return Outcome::ToolError(format!("cannot retain SMT input for {label}: {err}"));
        }
        let nonce = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(now) => now.as_nanos(),
            Err(err) => {
                return Outcome::ToolError(format!(
                    "cannot timestamp SMT input for {label}: {err}"
                ));
            }
        };
        let script_path = std::env::temp_dir().join(format!(
            "intentower-smt-{}-{nonce}-{}.smt2",
            std::process::id(),
            SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        if let Err(err) = write_script(&script_path, script) {
            return Outcome::ToolError(format!("SMT input for {label}: {err}"));
        }

        let result = crate::report::bounded_output(
            &self.bin,
            // A `sat` verdict is a candidate counterexample (SPEC-001), which
            // cvc5 only lets us read back with model generation on.
            &[
                OsString::from("--produce-models"),
                script_path.clone().into_os_string(),
            ],
            self.timeout,
        );
        let mut errors = Vec::new();
        if let Err(err) = std::fs::remove_file(&script_path) {
            errors.push(format!(
                "cannot remove temporary SMT input {script_path:?}: {err}"
            ));
        }
        if let Some(path) = retained_path
            && let Ok(run) = &result
            && let Err(err) = run.save_logs(path)
        {
            errors.push(format!("cannot retain solver logs for {label}: {err}"));
        }
        if !errors.is_empty() {
            let reason = errors.join("; ");
            return match &result {
                Ok(run) => tool_error(
                    &format!(
                        "{reason}; solver status {}; timed_out={}; stdout bytes: {:02x?}; stderr bytes: {:02x?}",
                        run.output.status, run.timed_out, run.output.stdout, run.output.stderr
                    ),
                    &String::from_utf8_lossy(&run.output.stdout),
                    &String::from_utf8_lossy(&run.output.stderr),
                ),
                Err(tool_err) => {
                    Outcome::ToolError(format!("{reason}; cannot run solver: {tool_err}"))
                }
            };
        }
        let result = match result {
            Ok(result) => result,
            Err(err) => {
                return Outcome::ToolError(format!("cannot run `{}`: {err}", self.bin.display()));
            }
        };
        let status = result.output.status;
        let (stdout, stderr) = match (
            std::str::from_utf8(&result.output.stdout),
            std::str::from_utf8(&result.output.stderr),
        ) {
            (Ok(stdout), Ok(stderr)) => (stdout, stderr),
            _ => {
                return tool_error(
                    &format!(
                        "solver output is not UTF-8 ({status}); stdout bytes: {:02x?}; stderr bytes: {:02x?}",
                        result.output.stdout, result.output.stderr
                    ),
                    &String::from_utf8_lossy(&result.output.stdout),
                    &String::from_utf8_lossy(&result.output.stderr),
                );
            }
        };
        if result.timed_out {
            return Outcome::Timeout;
        }

        match status.code() {
            None => tool_error(
                &format!("solver killed by signal ({status})"),
                stdout,
                stderr,
            ),
            Some(0) => verdict(stdout, stderr),
            Some(code) => tool_error(&format!("solver exited {code}"), stdout, stderr),
        }
    }
}

/// Exactly one verdict word, and no `(error …)` anywhere in stdout.
fn verdict(stdout: &str, stderr: &str) -> Outcome {
    let mut words: Vec<&str> = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.starts_with("(error") {
            return tool_error("solver reported an error", stdout, stderr);
        }
        if matches!(line, "sat" | "unsat" | "unknown" | "unsupported") {
            words.push(line);
        }
    }
    match words.len() {
        0 => tool_error("no verdict in solver output", stdout, stderr),
        1 => match words[0] {
            "sat" => Outcome::Sat,
            "unsat" => Outcome::Unsat,
            "unknown" => Outcome::Unknown(format!(
                "no proof conclusion; stdout:\n{stdout}\nstderr:\n{stderr}"
            )),
            _ => Outcome::Unsupported,
        },
        _ => tool_error(
            &format!("{} verdicts in one run", words.len()),
            stdout,
            stderr,
        ),
    }
}

/// Keep both complete streams after classifying a failed call. Diagnostics
/// belong to the evidence even when cvc5 writes its error to stdout.
fn tool_error(reason: &str, stdout: &str, stderr: &str) -> Outcome {
    Outcome::ToolError(format!("{reason}; stdout:\n{stdout}\nstderr:\n{stderr}"))
}

/// Reserve a path atomically. Never truncate, follow or clean up an existing
/// entry: only a successful create_new gives this call ownership of the file.
fn write_script(path: &Path, script: &str) -> Result<(), String> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|err| format!("cannot create SMT input {path:?}: {err}"))?;
    if let Err(err) = file.write_all(script.as_bytes()) {
        drop(file);
        let cleanup = std::fs::remove_file(path);
        return Err(format!(
            "cannot write SMT input {path:?}: {err}; cleanup: {cleanup:?}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::time::Instant;

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/smt")
    }

    fn script(name: &str) -> String {
        std::fs::read_to_string(fixtures().join(name))
            .unwrap_or_else(|err| panic!("fixture {name}: {err}"))
    }

    fn solver() -> Cvc5 {
        // PATH lookup by default; INTENTOWER_CVC5 overrides. If cvc5 is not
        // installed these tests fail loudly rather than skipping.
        Cvc5 {
            timeout: DEFAULT_TIMEOUT,
            ..Cvc5::from_env()
        }
    }

    #[test]
    fn competing_reservations_cannot_overwrite_another_solver_input() {
        // Force identical names, as if PID, counter and timestamp all collided.
        let path = std::env::temp_dir().join(format!(
            "intentower-reservation-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let barrier = std::sync::Barrier::new(2);
        let scripts = [
            script("qf_lia_unsat.smt2"),
            script("qf_lia_sat_counterexample.smt2"),
        ];
        let results = std::thread::scope(|scope| {
            let jobs: Vec<_> = scripts
                .iter()
                .map(|script| {
                    let barrier = &barrier;
                    let path = &path;
                    scope.spawn(move || {
                        barrier.wait();
                        write_script(path, script)
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|job| job.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        let winner = results.iter().position(|result| result.is_ok()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), scripts[winner]);
        assert!(write_script(&path, "replacement").is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), scripts[winner]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn an_existing_symlink_is_not_followed_or_removed() {
        let root = std::env::temp_dir().join(format!(
            "intentower-reservation-link-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let victim = root.join("original");
        let link = root.join("input.smt2");
        std::fs::write(&victim, "other run's input").unwrap();
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        assert!(write_script(&link, "replacement").is_err());
        assert_eq!(
            std::fs::read_to_string(&victim).unwrap(),
            "other run's input"
        );
        assert!(link.is_symlink());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Absolute path of the configured solver, for tests that need a real
    /// path (a PATH-relative `cvc5` cannot be a symlink target).
    fn real_binary() -> PathBuf {
        let configured = Cvc5::from_env().bin;
        if configured != Path::new("cvc5") {
            return configured;
        }
        std::env::var("PATH")
            .expect("PATH")
            .split(':')
            .map(|dir| Path::new(dir).join("cvc5"))
            .find(|path| path.exists())
            .expect("cvc5 is not on PATH")
    }

    #[test]
    fn unsat_script_decides_unsat() {
        assert_eq!(
            solver().check_sat("qf_lia_unsat", &script("qf_lia_unsat.smt2")),
            Outcome::Unsat
        );
    }

    #[test]
    fn sat_script_decides_sat() {
        assert_eq!(
            solver().check_sat(
                "qf_lia_sat_counterexample",
                &script("qf_lia_sat_counterexample.smt2")
            ),
            Outcome::Sat
        );
    }

    #[test]
    fn unknown_script_decides_unknown() {
        assert_eq!(
            solver().check_sat("unknown_quantified", &script("unknown_quantified.smt2")),
            Outcome::Unknown("no proof conclusion; stdout:\nunknown\n\nstderr:\n".to_string())
        );
    }

    #[test]
    fn unsupported_verdict_is_reported_as_unsupported() {
        assert_eq!(
            solver().check_sat("unsupported_only", &script("unsupported_only.smt2")),
            Outcome::Unsupported
        );
    }

    #[test]
    fn our_timeout_kills_a_slow_solver() {
        let slow = Cvc5 {
            timeout: Duration::from_secs(1),
            ..solver()
        };
        let started = Instant::now();
        let outcome = slow.check_sat("nonlinear_qf_nia", &script("nonlinear_qf_nia.smt2"));
        let elapsed = started.elapsed();
        assert_eq!(outcome, Outcome::Timeout);
        assert!(
            elapsed < Duration::from_secs(10),
            "timeout must fire promptly, took {elapsed:?}"
        );
    }

    #[test]
    fn a_missing_binary_is_a_tool_error_not_a_crash() {
        let missing = Cvc5 {
            bin: PathBuf::from("/nonexistent/intentower-cvc5"),
            timeout: DEFAULT_TIMEOUT,
        };
        let outcome = missing.check_sat("qf_lia_unsat", &script("qf_lia_unsat.smt2"));
        assert!(
            matches!(&outcome, Outcome::ToolError(why)
                if why.contains("exited 127")
                    && why.contains("/nonexistent/intentower-cvc5")
                    && why.contains("stderr:\n")
                    && why.contains("timeout:")),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_non_zero_exit_is_a_tool_error() {
        let outcome = solver().check_sat("malformed", &script("malformed.smt2"));
        assert!(
            matches!(&outcome, Outcome::ToolError(why)
                if why.contains("exited 1")
                    && why.contains("Parse Error")
                    && why.contains("stdout:")
                    && why.contains("stderr:")),
            "{outcome:?}"
        );
    }

    #[test]
    fn two_queries_in_one_script_is_a_tool_error() {
        // cvc5 otherwise rejects the second query itself. Enable incremental
        // mode only in this protocol-negative input to exercise two verdicts.
        let doubled = format!(
            "(set-option :incremental true)\n{}(check-sat)\n(check-sat)\n",
            script("qf_lia_unsat.smt2").replace("(check-sat)\n", "")
        );
        let outcome = solver().check_sat("two_queries", &doubled);
        assert!(
            matches!(&outcome, Outcome::ToolError(why)
                if why.contains("2 verdicts in one run")
                    && why.matches("unsat").count() == 2
                    && why.contains("stdout:")
                    && why.contains("stderr:")),
            "{outcome:?}"
        );
    }

    #[test]
    fn the_same_script_twice_gives_the_same_verdict() {
        let solver = solver();
        let script = script("qf_lia_unsat.smt2");
        assert_eq!(
            solver.check_sat("idem", &script),
            solver.check_sat("idem", &script)
        );
    }

    #[test]
    fn a_binary_path_with_spaces_runs() {
        // Argument-array invocation, so a path with spaces must work;
        // a shell-built command line would break here.
        let dir = std::env::temp_dir().join(format!("intentower spacey {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("cvc 5");
        std::os::unix::fs::symlink(real_binary(), &link).unwrap();
        let spaced = Cvc5 {
            bin: link.clone(),
            timeout: DEFAULT_TIMEOUT,
        };
        let outcome = spaced.check_sat("qf_lia_unsat", &script("qf_lia_unsat.smt2"));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(outcome, Outcome::Unsat);
    }
}
