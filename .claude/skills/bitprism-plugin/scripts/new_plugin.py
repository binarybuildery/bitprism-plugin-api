"""Creates a BitPrism plugin crate from a template that builds and passes its tests.

    python new_plugin.py <dir> --name "Display Name" --kind <kind> [--tag vX.Y.Z]
                         [--api-path <plugin_api dir>] [--member]

Kinds:
    cells      cells of a fixed size, with typing values (Render, Encode)
    cells-any  cells of any size, cut by one function shared by Render and Measure
    image      a picture (Images: image_size + image), with a preview test
    text       lines of text (Text)
    graph      a control-flow graph (Graph)

The crate is named after <dir>'s last part (lowercase, underscores). By default it is a workspace
of its own depending on the plugin API at a release tag. --api-path depends on a local plugin_api
instead. --member leaves out `[workspace]`, for a crate that joins an existing workspace, such as
the examples of the plugin API repository; add it to that workspace's `members` yourself.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

DEFAULT_TAG = "v1.2.0"
REPO = "https://github.com/binarybuildery/bitprism-plugin-api"
TEMPLATES = Path(__file__).resolve().parent / "templates"
KINDS = sorted(path.name for path in TEMPLATES.iterdir() if path.is_dir())


def camel(crate):
    return "".join(part[:1].upper() + part[1:] for part in crate.split("_") if part)


def manifest(crate, tag, api_path, member):
    if api_path:
        dependency = f'{{ path = "{Path(api_path).resolve().as_posix()}", features = ["plugin"] }}'
    else:
        dependency = f'{{ git = "{REPO}", tag = "{tag}", features = ["plugin"] }}'
    workspace = "" if member else "\n[workspace]\n"
    return f"""[package]
name = "{crate}"
version = "0.1.0"
edition = "2024"
publish = false
{workspace}
[lib]
crate-type = ["cdylib"]

[dependencies]
plugin_api = {dependency}
"""


def readme(name, crate, kind):
    return f"""# {name}

TODO: one paragraph on what the plugin shows, and what data it reads.

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick `{crate}.wasm` from
   `target/wasm32-wasip1/release/` (or wherever `CARGO_TARGET_DIR` points).
2. Open a file and select the data.
3. Right-click › **Convert to › {name}** (then the variant, if it has several).

Made from the `{kind}` template of the bitprism-plugin skill.
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dir", type=Path)
    parser.add_argument("--name", required=True, help="the name shown in BitPrism's menus")
    parser.add_argument("--kind", required=True, choices=KINDS)
    parser.add_argument("--tag", default=DEFAULT_TAG, help=f"plugin API release (default {DEFAULT_TAG})")
    parser.add_argument("--api-path", help="a local plugin_api directory instead of the tag")
    parser.add_argument("--member", action="store_true", help="join the enclosing workspace")
    args = parser.parse_args()

    crate = args.dir.resolve().name.lower().replace("-", "_")
    if not re.fullmatch(r"[a-z][a-z0-9_]*", crate):
        sys.exit(f"{args.dir.name!r} makes no crate name: use letters, digits and underscores")
    if args.dir.exists() and any(args.dir.iterdir()):
        sys.exit(f"{args.dir} is not empty")
    if '"' in args.name or not args.name.strip():
        sys.exit("the name must be non-empty and hold no double quote")

    substitutions = {"__NAME__": args.name.strip(), "__TYPE__": camel(crate), "__CRATE__": crate}
    src = args.dir / "src"
    src.mkdir(parents=True, exist_ok=True)
    for template in (TEMPLATES / args.kind).iterdir():
        text = template.read_text(encoding="utf-8")
        for key, value in substitutions.items():
            text = text.replace(key, value)
        (src / template.name).write_text(text, encoding="utf-8", newline="\n")
    (args.dir / "Cargo.toml").write_text(
        manifest(crate, args.tag, args.api_path, args.member), encoding="utf-8", newline="\n"
    )
    (args.dir / "README.md").write_text(
        readme(args.name.strip(), crate, args.kind), encoding="utf-8", newline="\n"
    )
    if not args.member:
        (args.dir / ".gitignore").write_text("/target\nCargo.lock\n", encoding="utf-8")

    print(f"Made {crate} ({args.kind}) in {args.dir}: Cargo.toml, README.md, src/lib.rs, src/tests.rs")
    print(f"The plugin's type is {camel(crate)}, after the folder; BitPrism shows it as {args.name.strip()!r}.")
    if args.member:
        print("Add its path to the enclosing workspace's members, then run cargo fmt.")
    else:
        # The templates' line breaks depend on the names put in them.
        formatted = subprocess.run(["cargo", "fmt", "--manifest-path", str(args.dir / "Cargo.toml")])
        if formatted.returncode != 0:
            print("cargo fmt failed: run it yourself")
    print(f"Check it: python {Path(__file__).with_name('check.py')} {args.dir}")


main()
