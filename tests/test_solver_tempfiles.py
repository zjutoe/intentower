"""RR-01: real CLI/solver temporary inputs, isolated under one shared TMPDIR."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/debug/intentower"
MODEL = """MACHINE m
VARIABLES x
INVARIANTS
 @inv1 x >= 0
EVENTS
 EVENT INITIALISATION
 THEN
  @act1 x := 0
 END
END
"""


class SolverTemporaryInputTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="intentower-solver-temp-test-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        (self.root / "shared-tmp").mkdir()
        self.env = os.environ.copy()
        self.env["TMPDIR"] = str(self.root / "shared-tmp")
        self.env.pop("INTENTOWER_CVC5", None)
        self.env.pop("INTENTOWER_TIMEOUT_SECS", None)
        self.real = shutil.which("cvc5")
        self.assertIsNotNone(self.real, "real cvc5 is required")

    def fixture(self, name, model=MODEL):
        root = self.root / name
        (root / "models").mkdir(parents=True)
        (root / "models/m.eventb").write_text(model)
        (root / "models/models.json").write_text(json.dumps({"MODEL-001": ["m.eventb"]}))
        return root

    def wrapper(self, root, body):
        path = root / "solver"
        path.write_text(
            f"#!{sys.executable}\nimport os,sys,time,subprocess\nfrom pathlib import Path\n"
            f"root=Path({str(root)!r})\nreal={self.real!r}\n"
            "if '--version' in sys.argv: os.execv(real,[real,*sys.argv[1:]])\n"
            + body + "\nos.execv(real,[real,*sys.argv[1:]])\n"
        )
        path.chmod(0o755)
        env = self.env.copy()
        env["INTENTOWER_CVC5"] = str(path)
        return env

    def command(self):
        return [str(CLI), "verify", "models", "--out", "out", "--timeout-secs", "5"]

    def test_removed_script_is_tool_error_and_keeps_solver_streams(self):
        root = self.fixture("removed")
        env = self.wrapper(root, """result=subprocess.run([real,*sys.argv[1:]],timeout=4)
Path(sys.argv[-1]).unlink()
print('solver-cleanup-marker',file=sys.stderr)
sys.exit(result.returncode)
""")
        p = subprocess.run(self.command(), cwd=root, env=env, capture_output=True, text=True, timeout=15)
        self.assertEqual(p.returncode, 2, p)
        self.assertNotIn("panicked", p.stderr)
        report = json.loads((root / "out/report.json").read_text())
        self.assertEqual(report["verification"]["status"], "INCOMPLETE")
        self.assertEqual(report["obligations"][0]["status"], "TOOL_ERROR")
        self.assertIn("unsat", report["obligations"][0]["detail"])
        self.assertIn("solver-cleanup-marker", report["obligations"][0]["detail"])

    def test_simultaneous_solvers_keep_their_own_inputs(self):
        roots = [self.fixture("good"), self.fixture("bad", MODEL.replace("x := 0", "x := -1"))]
        barrier = self.root / "barrier"
        barrier.mkdir()
        processes = []
        try:
            for root in roots:
                env = self.wrapper(root, f"""p=Path(sys.argv[-1])
(root/'script-path').write_text(str(p))
(root/'script-before').write_bytes(p.read_bytes())
barrier=Path({str(barrier)!r})
(barrier/root.name).touch()
deadline=time.monotonic()+3
while len(list(barrier.iterdir())) < 2:
    if time.monotonic() >= deadline: raise RuntimeError('solver overlap not established')
    time.sleep(0.01)
result=subprocess.run([real,*sys.argv[1:]],timeout=4)
(root/'script-after').write_bytes(p.read_bytes())
sys.exit(result.returncode)
""")
                processes.append(subprocess.Popen(self.command(), cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True))
            for root, process, code, verdict in zip(roots, processes, [0, 1], ["ALL_DISCHARGED", "CANDIDATE_COUNTEREXAMPLE"]):
                stdout, stderr = process.communicate(timeout=15)
                self.assertEqual(process.returncode, code, (stdout, stderr))
                report = json.loads((root / "out/report.json").read_text())
                self.assertEqual(report["verification"]["status"], verdict)
                artifacts = root / report["artifact_directory"]
                ids = json.loads((artifacts / "obligations.json").read_text())
                self.assertEqual(ids, [row["id"] for row in report["obligations"]])
                self.assertEqual((artifacts / "po-0001.smt2").read_bytes(), (root / "script-before").read_bytes())
                self.assertEqual((artifacts / "po-0001.stdout").read_text().strip(), "unsat" if code == 0 else "sat")
                self.assertEqual((artifacts / "po-0001.stderr").read_bytes(), b"")
                self.assertTrue((artifacts / "rossi.stdout").is_file())
                self.assertTrue((artifacts / "rossi.stderr").is_file())
                self.assertEqual((root / "script-before").read_bytes(), (root / "script-after").read_bytes())
                self.assertFalse(Path((root / "script-path").read_text()).exists())
            self.assertNotEqual(
                (roots[0] / "script-path").read_text(),
                (roots[1] / "script-path").read_text(),
            )
        finally:
            for process in processes:
                if process.poll() is None:
                    process.kill()
                    process.communicate(timeout=10)

    def test_artifact_write_failure_is_visible_and_retry_keeps_the_failed_run(self):
        root = self.fixture("blocked-log")
        # A preexisting entry in the exclusively created run cannot be replaced.
        env = self.wrapper(root, """run = next((root/'out/pog').glob('run-*'))
(run/'po-0001.stdout').write_text('reserved')
""")
        refused = subprocess.run(self.command(), cwd=root, env=env, capture_output=True, text=True, timeout=15)
        self.assertEqual(refused.returncode, 2, refused)
        report = json.loads((root / "out/report.json").read_text())
        self.assertEqual(report["verification"]["status"], "INCOMPLETE")
        self.assertIn("cannot retain solver logs", report["obligations"][0]["detail"])
        first = root / report["artifact_directory"]
        self.assertEqual((first / "po-0001.stdout").read_text(), "reserved")
        succeeded = subprocess.run(self.command(), cwd=root, env=self.env, capture_output=True, text=True, timeout=15)
        self.assertEqual(succeeded.returncode, 0, succeeded)
        second = root / json.loads((root / "out/report.json").read_text())["artifact_directory"]
        self.assertNotEqual(first, second)
        self.assertEqual((first / "po-0001.stdout").read_text(), "reserved")
        self.assertEqual((second / "po-0001.stdout").read_bytes(), b"unsat\n")

    def test_long_legal_label_does_not_become_a_filename(self):
        root = self.fixture("long-label", MODEL.replace("inv1", "i" * 230))
        p = subprocess.run(self.command(), cwd=root, env=self.env, capture_output=True, text=True, timeout=15)
        self.assertEqual(p.returncode, 0, p)
        report = json.loads((root / "out/report.json").read_text())
        self.assertEqual(report["obligations"][0]["status"], "SMT_DISCHARGED")

    def test_non_utf8_and_cleanup_failure_keep_both_raw_streams(self):
        root = self.fixture("non-utf8-cleanup")
        env = self.wrapper(root, """subprocess.run([real,*sys.argv[1:]],check=True,timeout=4)
os.write(1, b'\\xff')
os.write(2, b'\\xfe')
os.unlink(sys.argv[-1])
sys.exit(7)
""")
        p = subprocess.run(self.command(), cwd=root, env=env, capture_output=True, text=True, timeout=15)
        self.assertEqual(p.returncode, 2, p)
        report = json.loads((root / "out/report.json").read_text())
        row = report["obligations"][0]
        artifacts = root / report["artifact_directory"]
        self.assertEqual((artifacts / "po-0001.stdout").read_bytes(), b"unsat\n\xff")
        self.assertEqual((artifacts / "po-0001.stderr").read_bytes(), b"\xfe")
        self.assertEqual(row["status"], "TOOL_ERROR")
        for detail in ("cannot remove", "ff", "fe", "unsat", "exit status: 7"):
            self.assertIn(detail, row["detail"])

    def test_non_utf8_solver_streams_are_tool_errors_not_panics(self):
        for stream in (1, 2):
            for exit_code in (0, 7):
                with self.subTest(stream=stream, exit_code=exit_code):
                    root = self.fixture(f"non-utf8-{stream}-{exit_code}")
                    env = self.wrapper(root, f"""subprocess.run([real,*sys.argv[1:]],check=True,timeout=4)
os.write({stream}, b'original-byte-marker\\xff\\n')
sys.exit({exit_code})
""")
                    p = subprocess.run(self.command(), cwd=root, env=env, capture_output=True, text=True, timeout=15)
                    self.assertEqual(p.returncode, 2, p)
                    self.assertNotIn("panicked", p.stderr)
                    report = json.loads((root / "out/report.json").read_text())
                    row = report["obligations"][0]
                    self.assertEqual(row["status"], "TOOL_ERROR")
                    self.assertEqual(report["verification"]["status"], "INCOMPLETE")
                    for detail in ("not UTF-8", "ff", "unsat", "original-byte-marker"):
                        self.assertIn(detail, row["detail"])


if __name__ == "__main__":
    unittest.main()
