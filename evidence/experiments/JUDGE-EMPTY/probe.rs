// Appended to the crate root in both temporary builds.
#[unsafe(no_mangle)]
pub fn spec004_empty_can_pass(
    build_ok: bool,
    inventory_complete: bool,
    outcomes: Vec<gate::policy::Outcome>,
) -> bool {
    if outcomes.len() != 0 {
        return false;
    }
    let decision = gate::policy::judge(build_ok, inventory_complete, outcomes);
    let violation = matches!(decision.verdict, gate::policy::Verdict::Pass);
    // Observe the return from judge before running any Decision destructor.
    std::mem::forget(decision);
    violation
}
