"""Check SPEC-004 §4.1 using the optimized returns of the real Rust call."""
import ctypes as ffi
import difflib
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
POLICY = Path("crates/intentower-cli/src/gate/policy.rs")
LIB = POLICY.parents[1] / "lib.rs"
GUARD = "inventory_complete && !outcomes.is_empty() && all_discharged"


def run(args, cwd=ROOT, stdin=None):
    return subprocess.run(args, cwd=cwd, input=stdin, text=True, stdout=subprocess.PIPE,
                          check=True, timeout=300).stdout.strip()


def replace_once(source, before, after):
    if source.count(before) != 1:
        raise ValueError(f"expected exactly one occurrence of {before!r}")
    return source.replace(before, after)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def return_values(bitcode, llvm_lib):
    """Read every ret operand via the producing compiler's typed LLVM C API."""
    llvm = ffi.CDLL(str(llvm_lib))
    ptr, string, uint = ffi.c_void_p, ffi.c_char_p, ffi.c_uint

    def bind(name, result, *args):
        fn = getattr(llvm, "LLVM" + name)
        fn.restype, fn.argtypes = result, args
        return fn

    buffer, module, error = ptr(), ptr(), string()
    read = bind("CreateMemoryBufferWithContentsOfFile", ffi.c_int, string,
                ffi.POINTER(ptr), ffi.POINTER(string))
    if read(bytes(bitcode), ffi.byref(buffer), ffi.byref(error)):
        raise ValueError(error.value)
    if bind("ParseBitcode2", ffi.c_int, ptr, ffi.POINTER(ptr))(buffer, ffi.byref(module)):
        raise ValueError("invalid LLVM bitcode")
    bind("DisposeMemoryBuffer", None, ptr)(buffer)
    try:
        function = bind("GetNamedFunction", ptr, ptr, string)(module, b"spec004_empty_can_pass")
        if not function:
            raise ValueError("missing probe")
        block = bind("GetFirstBasicBlock", ptr, ptr)(function)
        values = []
        while block:
            term = bind("GetBasicBlockTerminator", ptr, ptr)(block)
            if bind("IsAReturnInst", ptr, ptr)(term):
                if bind("GetNumOperands", ffi.c_int, ptr)(term) != 1:
                    raise ValueError("missing return operand")
                operand = bind("GetOperand", ptr, ptr, uint)(term, 0)
                ty = bind("TypeOf", ptr, ptr)(operand)
                if ty != bind("Int1Type", ptr)():
                    raise ValueError("expected an i1 return")
                value = "arbitrary_bool"
                if bind("IsAConstantInt", ptr, ptr)(operand):
                    bit = bind("ConstIntGetZExtValue", ffi.c_ulonglong, ptr)(operand)
                    value = ["false", "true"][bit]
                values.append(value)
            block = bind("GetNextBasicBlock", ptr, ptr)(block)
        if not values:
            raise ValueError("probe has no normal return instruction")
        return values
    finally:
        bind("DisposeModule", None, ptr)(module)


def check_variant(tmp, name, source, llvm_lib):
    work = tmp / name
    work.mkdir()
    for p in ["Cargo.toml", "Cargo.lock"]:
        shutil.copyfile(ROOT / p, work / p)
    shutil.copytree(ROOT / "crates", work / "crates")
    # Same inlining hint on both builds. The body of judge stays in its real module.
    (work / POLICY).write_text(replace_once(source, "pub fn judge(",
                                            "#[inline(always)]\npub fn judge("))
    with (work / LIB).open("a") as f:
        f.write("\n" + (HERE / "probe.rs").read_text())
    bc = work / "probe.bc"
    args = ["cargo", "rustc", "--offline", "--locked", "--manifest-path", str(work / "Cargo.toml"),
            "--target-dir", str(tmp / "target"), "-p", "intentower-cli", "--lib",
            "--message-format=json", "--", f"--emit=llvm-bc={bc}", "-C", "opt-level=3",
            "-C", "codegen-units=1", "-C", "debuginfo=0"]
    artifacts = [json.loads(line) for line in run(args, cwd=work).splitlines()]
    libs = [Path(f) for a in artifacts if a.get("reason") == "compiler-artifact"
            and a["target"]["name"] == "intentower_cli" for f in a["filenames"]
            if f.endswith(".rlib")]
    lib, = libs
    values = return_values(bc, llvm_lib)
    # Overapproximate: even unreachable return sites are permitted, and a
    # nonconstant i1 may take either value. Only UNSAT excludes a violation.
    query = ("(set-logic QF_UF)\n(declare-const arbitrary_bool Bool)\n"
             + "(assert (or false " + " ".join(values) + "))\n(check-sat)\n")
    answer = run(["cvc5", "--lang=smt2", "--tlimit=10000"], stdin=query)
    replay = work / "replay"
    run(["rustc", "--edition=2024", str(HERE / "replay.rs"), "--extern",
         f"intentower_cli={lib}", "-L", f"dependency={lib.parent / 'deps'}", "-o", str(replay)])
    rows = run([str(replay)]).splitlines()
    mutant = name == "mutant"
    expected = ["false false INCOMPLETE false", "false true INCOMPLETE false",
                "true false INCOMPLETE false",
                "true true PASS true" if mutant else "true true INCOMPLETE false"]
    if rows != expected or answer != ("sat" if mutant else "unsat"):
        raise RuntimeError(f"{name}: SMT={answer}, replay={rows}")
    return dict(policy_body_sha256=hashlib.sha256(source.encode()).hexdigest(),
                compiled_policy_sha256=sha(work / POLICY), compiled_lib_root_sha256=sha(work / LIB),
                returns_i1=values, smt2=query, cvc5=answer, replay=rows)


def main():
    source = (ROOT / POLICY).read_text()
    mutant = replace_once(source, GUARD, "inventory_complete && all_discharged")
    sysroot = Path(run(["rustc", "--print", "sysroot"]))
    llvm_lib, = (sysroot / "lib").glob("libLLVM.so.*")
    paths = ["Cargo.toml", "Cargo.lock", "docs/INT-004.md", "docs/SPEC-004.md",
             "models/gate/models.json", "models/gate/m0.eventb", "models/gate/m1.eventb",
             *(str(p.relative_to(ROOT)) for p in sorted(HERE.glob("*.rs"))), str(Path(__file__).resolve().relative_to(ROOT))]
    result = dict(task="JUDGE-EMPTY", head=run(["git", "rev-parse", "HEAD"]),
                  input_sha256={p: sha(ROOT / p) for p in paths},
                  rustc=run(["rustc", "-Vv"]), cargo=run(["cargo", "-V"]),
                  llvm_library=llvm_lib.name, cvc5=run(["cvc5", "--version"]).splitlines()[0],
                  mutation="".join(difflib.unified_diff(source.splitlines(True), mutant.splitlines(True),
                                                        fromfile=str(POLICY), tofile="mutant/" + str(POLICY))))
    with tempfile.TemporaryDirectory(prefix="intentower-empty-") as tmp:
        for name, body in [("original", source), ("mutant", mutant)]:
            result[name] = check_variant(Path(tmp), name, body, llvm_lib)
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
