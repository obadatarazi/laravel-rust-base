#!/usr/bin/env python3
"""Compile every Rust example in book/rust/*.md and report the results.

Rules, from the info string of each fenced block:
  rust          must compile, and the program must exit 0 when run
  rust,fails    must NOT compile (it documents a compiler error)
  rust,snippet  and rust,laravel are not checked here
"""
import pathlib
import re
import subprocess
import sys
import tempfile

BOOK = pathlib.Path(__file__).resolve().parent.parent
FENCE = re.compile(r"^```(\S*)\s*$")


def blocks(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    info, body, start = None, [], 0
    for number, line in enumerate(lines, 1):
        if info is None:
            match = FENCE.match(line)
            if match and match.group(1).startswith("rust"):
                info, body, start = match.group(1), [], number
        elif line.strip() == "```":
            yield info, "\n".join(body), start
            info = None
        else:
            body.append(line)


def compile_and_run(source, workdir, name):
    src = pathlib.Path(workdir) / f"{name}.rs"
    exe = pathlib.Path(workdir) / name
    src.write_text(source, encoding="utf-8")
    built = subprocess.run(
        ["rustc", "--edition", "2024", "-o", str(exe), str(src)],
        capture_output=True, text=True,
    )
    if built.returncode != 0:
        return False, built.stderr
    ran = subprocess.run([str(exe)], capture_output=True, text=True, timeout=20)
    return ran.returncode == 0, ran.stderr


def main():
    failures = 0
    checked = 0
    with tempfile.TemporaryDirectory() as workdir:
        for path in sorted((BOOK / "rust").glob("*.md")):
            for index, (info, source, line) in enumerate(blocks(path), 1):
                label = f"{path.name}:{line}"
                if info == "rust":
                    checked += 1
                    ok, message = compile_and_run(source, workdir, f"ok_{path.stem}_{index}")
                    if not ok:
                        failures += 1
                        print(f"FAIL  {label} should compile and run\n{message[:800]}")
                    else:
                        print(f"ok    {label}")
                elif info == "rust,fails":
                    checked += 1
                    ok, _ = compile_and_run(source, workdir, f"bad_{path.stem}_{index}")
                    if ok:
                        failures += 1
                        print(f"FAIL  {label} was expected to fail but compiled")
                    else:
                        print(f"ok    {label} fails as documented")
    print(f"\n{checked} examples checked, {failures} failure(s).")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
