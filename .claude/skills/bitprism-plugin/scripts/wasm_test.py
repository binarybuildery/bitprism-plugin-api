"""Runs a plugin's tests compiled to wasm32-wasip1, under Node, so timings are wasm timings:

    python wasm_test.py <crate dir> [test name filter] [--ignored]

Builds the tests in release for wasm32-wasip1 and runs them with run_wasi.mjs (Node 18 or newer).
Use it for an ignored test that times the largest input the limits allow: native timings run
several times faster than BitPrism's wasm, and the budgets (80 ms, 5 s) are for wasm. Tests that
read files outside `include_bytes!` can't, since the runner gives no file system.
"""

import json
import subprocess
import sys
from pathlib import Path

RUNNER = Path(__file__).with_name("run_wasi.mjs")


def main():
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    manifest = Path(args.pop(0)).resolve() / "Cargo.toml"
    ignored = "--ignored" in args
    filters = [arg for arg in args if arg != "--ignored"]
    build = subprocess.run(
        ["cargo", "test", "--manifest-path", str(manifest), "--target", "wasm32-wasip1",
         "--release", "--no-run", "--message-format=json"],
        capture_output=True, text=True,
    )
    tests = [
        message["executable"]
        for message in map(json.loads, build.stdout.splitlines())
        if message.get("reason") == "compiler-artifact"
        and message.get("profile", {}).get("test")
        and message.get("executable")
        and Path(message["manifest_path"]).resolve() == manifest
    ]
    if build.returncode != 0 or not tests:
        print(build.stderr[-4000:])
        sys.exit("the tests did not build for wasm32-wasip1")
    harness = [*filters, "--nocapture", "--test-threads=1", *(["--ignored"] if ignored else [])]
    failed = False
    for test in tests:
        print(f"== {test}", flush=True)
        run = subprocess.run(["node", "--no-warnings", str(RUNNER), test, *harness])
        failed |= run.returncode != 0
    sys.exit(1 if failed else 0)


main()
