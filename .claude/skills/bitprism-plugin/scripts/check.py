"""Runs the checks a BitPrism plugin should pass, as the plugin API repository's CI does:

    python check.py [crate dir] [--verbose]      (default: the current directory)

1. cargo fmt --check
2. cargo clippy for wasm32-wasip1, all targets, -D warnings
3. cargo test
4. cargo test on a 32-bit target, when one is installed: usize is 32 bits in wasm, and a native
   64-bit test run cannot see an overflow there
5. cargo build for wasm32-wasip1, release, and where the .wasm is

Runs every step and prints one line each, with the end of a failing step's output (all of every
step's output with --verbose). Also prints where the guide of the pinned plugin API release is.
Exits non-zero if any step failed.
"""

import json
import platform
import subprocess
import sys
from pathlib import Path

WASM = "wasm32-wasip1"
# The 32-bit target that runs on this machine, if any.
THIRTY_TWO_BIT = {"Windows": "i686-pc-windows-msvc", "Linux": "i686-unknown-linux-gnu"}
TAIL_LINES = 40


def run(title, command, verbose):
    if verbose:
        print(f"\n== {title}: {' '.join(command)}", flush=True)
        passed = subprocess.run(command).returncode == 0
    else:
        done = subprocess.run(command, capture_output=True, text=True, errors="replace")
        passed = done.returncode == 0
        if not passed:
            lines = (done.stdout + done.stderr).rstrip().splitlines()
            print(f"\n== {title} failed: {' '.join(command)}")
            print("\n".join(lines[-TAIL_LINES:]))
    print(f"  {'ok  ' if passed else 'FAIL'} {title}", flush=True)
    return passed


def installed_targets():
    try:
        out = subprocess.run(
            ["rustup", "target", "list", "--installed"], capture_output=True, text=True
        ).stdout
    except FileNotFoundError:
        return set()
    return set(out.split())


def main():
    args = [arg for arg in sys.argv[1:] if arg != "--verbose"]
    verbose = "--verbose" in sys.argv
    crate = Path(args[0] if args else ".").resolve()
    manifest = crate / "Cargo.toml"
    if not manifest.is_file():
        sys.exit(f"no Cargo.toml in {crate}")
    path = ["--manifest-path", str(manifest)]
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", *path],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    package = next(p for p in meta["packages"] if Path(p["manifest_path"]).resolve() == manifest)
    name = package["name"]
    api = next((p for p in meta["packages"] if p["name"] == "plugin_api"), None)
    if api:
        guide = Path(api["manifest_path"]).parent / "README.md"
        if not guide.is_file():  # in the plugin API repository, the guide is its README
            guide = Path(api["manifest_path"]).parent.parent / "README.md"
        print(f"plugin_api {api['version']}; its guide: {guide}")
    select = [*path, "-p", name]
    targets = installed_targets()

    results = []
    if WASM not in targets:
        print(f"wasm32-wasip1 is missing: rustup target add {WASM}")
        results.append(False)
    results.append(run("fmt", ["cargo", "fmt", *path, "-p", name, "--check"], verbose))
    results.append(run(
        "clippy (wasm)",
        ["cargo", "clippy", *select, "--target", WASM, "--all-targets", "--", "-D", "warnings"],
        verbose,
    ))
    results.append(run("tests", ["cargo", "test", *select], verbose))
    small = THIRTY_TWO_BIT.get(platform.system())
    if small and small in targets:
        results.append(run("tests (32-bit)", ["cargo", "test", *select, "--target", small], verbose))
    else:
        hint = f"rustup target add {small}" if small else "no 32-bit target runs here"
        print(f"  skip tests (32-bit): {hint}; keep products of lengths in u64")
    built = run("wasm build", ["cargo", "build", *select, "--target", WASM, "--release"], verbose)
    results.append(built)

    if built:
        wasm = Path(meta["target_directory"]) / WASM / "release" / f"{name}.wasm"
        print(f"\nPlugin: {wasm}\nLoad it in BitPrism with Plugins > Load Plugin...")
    sys.exit(0 if all(results) else 1)


main()
