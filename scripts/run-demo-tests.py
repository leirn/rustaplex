#!/usr/bin/env python3
"""Plays the open-supaplex demo test suite with `rustaplex -u`.

Usage: scripts/run-demo-tests.py <rustaplex binary> <open-supaplex tests folder>

Tests listed in scripts/demo-known-failures.txt do not fail the run: they are
the demos where the port still differs from open-supaplex. The run fails on
any other failure, and reports known failures that now pass, to remove them
from the list.

Suites, as in open-supaplex tests/run-tests.rb: every folder of solves/ and
regressions/solves must succeed (exit code 0), regressions/failures must fail
(exit code 1). The game runs from the repository root, for resources/.
"""
import concurrent.futures
import glob
import os
import subprocess
import sys

binary = os.path.abspath(sys.argv[1])
tests = os.path.abspath(sys.argv[2])
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

suites = [(d, 0) for d in sorted(glob.glob(f"{tests}/solves/*")) if os.path.isdir(d)]
suites += [(f"{tests}/regressions/solves", 0), (f"{tests}/regressions/failures", 1)]


def run(path, expected):
    try:
        result = subprocess.run([binary, "-u", path], cwd=root, capture_output=True, timeout=120)
        code = result.returncode
    except subprocess.TimeoutExpired:
        code = "timeout"
    return path, code == expected, code


total = passed = 0
failures = []
with concurrent.futures.ThreadPoolExecutor(max_workers=(os.cpu_count() or 2) * 2) as pool:
    for suite, expected in suites:
        files = sorted(f for f in glob.glob(f"{suite}/*") if f.lower().endswith(".sp"))
        results = list(pool.map(lambda f: run(f, expected), files))
        ok = sum(1 for _, good, _ in results if good)
        bad = [(os.path.relpath(p, tests), code) for p, good, code in results if not good]
        print(f"{os.path.relpath(suite, tests)}: {ok}/{len(files)}", flush=True)
        total += len(files)
        passed += ok
        failures += bad

known_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "demo-known-failures.txt")
with open(known_path) as file:
    known = {line.strip() for line in file if line.strip() and not line.startswith("#")}
failed = {path for path, _ in failures}
new = [(path, code) for path, code in failures if path not in known]
fixed = sorted(known - failed)

print(f"\nPassed {passed}/{total} ({len(failed & known)} known failures)")
for path, code in new:
    print(f"  NEW FAILURE {path} (exit {code})")
for path in fixed:
    print(f"  NOW PASSES {path} (remove it from demo-known-failures.txt)")
sys.exit(1 if new else 0)
