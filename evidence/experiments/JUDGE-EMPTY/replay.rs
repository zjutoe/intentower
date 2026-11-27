use intentower_cli::{gate::policy::judge, spec004_empty_can_pass};

fn main() {
    for build in [false, true] {
        for complete in [false, true] {
            let verdict = judge(build, complete, Vec::new()).verdict.as_str();
            let violation = spec004_empty_can_pass(build, complete, Vec::new());
            assert_eq!(violation, verdict == "PASS");
            println!("{build} {complete} {verdict} {violation}");
        }
    }
}
