//! SPEC-003: capture baseline authority before fallible policy validation.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use intentower_cli::baseline::{self, Baseline};
use intentower_cli::gate::policy::{self, Decision};
use intentower_cli::gate::provenance::{self, Input};
use serde_json::Value;

pub struct StartingBaseline {
    root: PathBuf,
    baseline: Baseline,
    input: Input,
}

pub struct ModelSelection<'a> {
    pub id: &'a str,
    pub directory: &'a Path,
    pub files: &'a [String],
}

pub struct GateContext<'a> {
    selection: ModelSelection<'a>,
    starting: StartingBaseline,
    inputs: Vec<Input>,
    pub expected_versions: BTreeMap<String, String>,
}

fn read_regular(path: &Path) -> Result<Vec<u8>, String> {
    let metadata =
        std::fs::metadata(path).map_err(|err| format!("cannot inspect input {path:?}: {err}"))?;
    if !metadata.is_file() {
        return Err(format!("input is not a regular file: {path:?}"));
    }
    std::fs::read(path).map_err(|err| format!("cannot read input {path:?}: {err}"))
}

impl StartingBaseline {
    pub fn capture(root: &Path) -> Result<Self, String> {
        let path = root.join("approvals/baseline.json");
        let bytes =
            read_regular(&path).map_err(|err| format!("cannot read baseline {path:?}: {err}"))?;
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|err| format!("invalid baseline {path:?}: {err}"))?;
        let baseline = Baseline {
            sha256: serde_json::from_value(value["sha256"].clone())
                .map_err(|err| format!("invalid baseline sha256 {path:?}: {err}"))?,
            model_ids: match value.get("model_ids") {
                None | Some(Value::Null) => BTreeMap::new(),
                Some(ids) => serde_json::from_value(ids.clone())
                    .map_err(|err| format!("invalid baseline model_ids {path:?}: {err}"))?,
            },
        };
        Ok(Self {
            root: root.to_path_buf(),
            baseline,
            input: Input {
                role: "other",
                path: path.to_string_lossy().to_string(),
                sha256: provenance::sha256(&bytes),
            },
        })
    }

    pub fn protected_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<_> = self
            .baseline
            .sha256
            .keys()
            .map(|p| self.root.join(p))
            .collect();
        for sources in self.baseline.model_ids.values() {
            if let Some(parent) = sources.first().and_then(|s| Path::new(s).parent()) {
                paths.push(self.root.join(parent).join("models.json"));
            }
        }
        paths
    }

    fn check_selection(&self, selected: &ModelSelection<'_>) -> Result<(), String> {
        let Some(pinned) = self.baseline.model_ids.get(selected.id) else {
            return Ok(());
        };
        let owner = pinned
            .first()
            .and_then(|p| Path::new(p).parent())
            .ok_or_else(|| format!("pinned {} has no manifest directory", selected.id))?;
        let expected = self.root.join(owner);
        let resolve = |path: &Path| {
            path.canonicalize()
                .map_err(|err| format!("cannot resolve model directory {path:?}: {err}"))
        };
        if resolve(selected.directory)? != resolve(&expected)? {
            return Err(format!(
                "{} is reserved by {:?}; selected {:?}",
                selected.id,
                expected.join("models.json"),
                selected.directory.join("models.json")
            ));
        }
        let mut actual: Vec<_> = selected.files.iter().map(|p| owner.join(p)).collect();
        let mut frozen: Vec<_> = pinned.iter().map(Path::new).collect();
        actual.sort();
        frozen.sort();
        if actual != frozen {
            return Err(format!(
                "{} selected sources {actual:?} differ from pinned sources {frozen:?}",
                selected.id
            ));
        }
        Ok(())
    }

    fn problems(&self, selected: &ModelSelection<'_>) -> Vec<String> {
        // Reject stable special/unreadable files before calling the legacy
        // hash API. This is a workflow guard, not concurrent-process isolation.
        let unreadable: Vec<_> = self
            .protected_paths()
            .iter()
            .filter_map(|path| read_regular(path).err())
            .collect();
        if !unreadable.is_empty() {
            return unreadable;
        }
        baseline::check(&self.root, &self.baseline)
            .iter()
            .map(ToString::to_string)
            .chain(self.check_selection(selected).err())
            .collect()
    }

    pub fn prepare<'a>(
        self,
        policy: &Path,
        selection: ModelSelection<'a>,
    ) -> Result<GateContext<'a>, String> {
        let policy_bytes = read_regular(policy)
            .map_err(|err| format!("cannot read selected policy {policy:?}: {err}"))?;
        let problems = self.problems(&selection);
        if !problems.is_empty() {
            return Err(format!(
                "baseline {:?} rejected: {}",
                self.input.path,
                problems.join("; ")
            ));
        }
        let selected = std::fs::canonicalize(policy)
            .map_err(|err| format!("cannot resolve selected policy {policy:?}: {err}"))?;
        let pinned = self.baseline.sha256.iter().find(|(path, _)| {
            std::fs::canonicalize(self.root.join(path)).is_ok_and(|path| path == selected)
        });
        let Some((_, expected_hash)) = pinned else {
            return Err(format!(
                "selected policy is not pinned by {:?}: {policy:?}",
                self.input.path
            ));
        };
        let policy_hash = provenance::sha256(&policy_bytes);
        if &policy_hash != expected_hash {
            return Err(format!(
                "selected policy snapshot hash differs from baseline: {policy:?}"
            ));
        }
        let value: Value = serde_json::from_slice(&policy_bytes)
            .map_err(|err| format!("invalid policy JSON {policy:?}: {err}"))?;
        if !value.is_object() {
            return Err(format!("policy must be a JSON object: {policy:?}"));
        }
        let versions = value["expected_tool_versions"].as_object().ok_or_else(|| {
            format!("policy expected_tool_versions must be an object: {policy:?}")
        })?;
        if versions.len() != 2 || !versions.contains_key("rossi") || !versions.contains_key("cvc5")
        {
            return Err(format!(
                "policy expected_tool_versions must contain exactly rossi and cvc5: {policy:?}"
            ));
        }
        let mut expected_versions = BTreeMap::new();
        for tool in ["rossi", "cvc5"] {
            let version = versions[tool]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| {
                    format!(
                        "policy expected_tool_versions.{tool} must be a nonempty string: {policy:?}"
                    )
                })?;
            expected_versions.insert(tool.to_string(), version.to_string());
        }
        let inputs = vec![
            self.input.clone(),
            Input {
                role: provenance::POLICY,
                path: policy.to_string_lossy().to_string(),
                sha256: policy_hash,
            },
        ];
        Ok(GateContext {
            selection,
            starting: self,
            inputs,
            expected_versions,
        })
    }
}

impl GateContext<'_> {
    pub fn finish(&self, mut decision: Decision, manifest: Input) -> Decision {
        decision.inputs.extend(self.inputs.iter().cloned());
        decision.inputs.push(manifest);
        let mut changed: Vec<String> = self
            .starting
            .problems(&self.selection)
            .iter()
            .map(|err| format!("STALE: starting baseline: {err}"))
            .collect();
        for input in &decision.inputs {
            match read_regular(Path::new(&input.path)) {
                Ok(bytes) if provenance::sha256(&bytes) == input.sha256 => {}
                Ok(_) => changed.push(format!(
                    "STALE: input changed since starting snapshot: {}",
                    input.path
                )),
                Err(err) => changed.push(format!("STALE: cannot re-read {}: {err}", input.path)),
            }
        }
        if changed.is_empty() {
            return decision;
        }
        let reason = changed.join("; ");
        for row in &mut decision.outcomes {
            row.mark_stale(&reason);
        }
        let prior_reasons = decision.reasons;
        let raw_outcomes = decision.raw_outcomes;
        let mut stale = policy::judge(
            decision.build_ok,
            decision.inventory_issues.is_empty(),
            decision.outcomes,
        );
        stale.inputs = decision.inputs;
        stale.raw_outcomes = raw_outcomes;
        stale.inventory_issues = decision.inventory_issues;
        stale.reasons.extend(
            prior_reasons
                .into_iter()
                .map(|reason| format!("Before input drift: {reason}")),
        );
        stale.reasons.extend(changed);
        stale
    }
}
