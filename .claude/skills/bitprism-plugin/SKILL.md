---
name: bitprism-plugin
description: Build, extend or debug a BitPrism plugin, the WebAssembly (wasm32-wasip1, Extism) add-ons that teach the BitPrism bit/hex editor a new data type, written in Rust against the `plugin_api` crate. Use this whenever someone wants BitPrism to show data as cells, a picture, lines of text or a control-flow graph; to decode a file format, protocol, instruction set, signal or bitstream inside BitPrism; to type values back in (`encode`); or mentions `plugin_api`, `export!`, `ShownAs`, `Render`, `Measure`, `Images`, `image_size`, `Text`, `Graph`, `check::cells` or bitprism-plugin-api, even if they don't say "plugin". It scaffolds a working crate in one command, lists the rules BitPrism holds plugins to, runs the same checks as CI and times the plugin in real wasm.
---

# BitPrism plugins

A plugin adds a data type to BitPrism. It is a Rust `cdylib` built for `wasm32-wasip1`, implementing
traits from the `plugin_api` crate; `plugin_api::export!` turns them into the exports BitPrism calls.
It runs sandboxed: no files, no network, and every answer must depend only on its input, because
BitPrism caches results until the bits change.

[references/api.md](references/api.md) has the types for each kind of plugin, variants, colors, the
`check` functions and the limits; read it before writing code. The full guide is the `README.md` of
the plugin API at the release you pin; `scripts/check.py` prints where it is on disk. When the two
disagree, the guide wins.

## 1. Pick how the data is shown

| The data is… | Show it as | Traits | Template |
|---|---|---|---|
| values of one size: numbers, addresses, records | cells of a fixed size | `Render` (+ `Encode` to type values) | `cells` |
| things of varying length: frames, instructions, TLVs, runs | cells of any size | `Render` + `Measure` | `cells-any` |
| a picture, or anything worth drawing: maps, charts, spectra | an image | `Images` | `image` |
| a report about the whole: listings, decoded output, summaries | lines of text | `Text` | `text` |
| code with branches | a control-flow graph | `Graph` | `graph` |

Some data fits two rows. A disassembly or a TLV walk can be cells of any size, which sit on their own
bytes, can be edited and can point elsewhere with `links`, or lines of text, which can start with a
summary and annotate freely but are read-only and drawn apart from the bytes. Ask what the user will
do with it: work on the bytes (cells), or read a report (text).

One plugin can offer several types as **variants** (`LE`/`BE`, `linear`/`log`), each shown its own
way; see the reference. Name the plugin and its variants for good: BitPrism stores typed data by
those names, so renaming one orphans what users typed with it.

## 2. Scaffold

```sh
python <this skill>/scripts/new_plugin.py <dir> --name "Display Name" --kind <template>
```

It writes `Cargo.toml` (pinned to a release tag), `src/lib.rs`, `src/tests.rs` and a README stub,
then formats them. The Rust type is named after the folder; `--name` is what BitPrism's menus show.
The crate already passes every check, so each step after this one changes a working plugin. Inside
a workspace that should own the crate, such as the plugin API repository's `examples/`, add
`--member` and list the crate in the workspace's `members`. `--api-path` builds against a local
`plugin_api` checkout instead of the tag.

## 3. Write the decoder

Read the template first: its comments mark what each export must do. Then:

- Keep the format logic in plain functions over bytes or `&impl Bits` and the trait impls thin, so
  tests call the logic directly.
- **Data that isn't your format is an answer, not an error.** Show a dimmed `?` cell, a cell saying
  what broke, or `Invalid { reason }` for images and text. `Err` means the plugin has a bug: BitPrism
  logs it and shows a warning sign.
- Read bits through `Bits` (`bit`, `read_bits`, `whole_bytes`). Bits are packed lowest first: bit
  `i` is bit `i % 8` of byte `i / 8`, and `read_bits` gives the first bit as the lowest.
- Data longer than 256 MiB never reaches `image` or `text`: BitPrism shows a reason in the row
  instead. And `check::cells` refuses an empty answer, so don't test `render` on 0 bits.

## 4. Test with a real sample

- Make a sample input under `samples/`, written by a small script (Python is fine) that does not
  share code with the plugin, and read it in tests with `include_bytes!`. An independent reading of
  the format catches what round-trip tests cannot, since an encoder and a decoder can share one
  misunderstanding. Compare against a reference tool's output where one exists (`pickletools.dis`,
  `candump`, a spec's examples, published check values).
- Hold every answer to `plugin_api::check` (see the reference); BitPrism applies the same rules.
  Text has no check: its rules are in the reference.
- Test the edges: data cut off, a partial last byte, and the largest input the limits allow.
- With `Encode` and an `input_pattern`: what `render` writes must match the pattern in full, because
  the edit prompt starts with it. BitPrism uses the `regex` crate, so a test can check it with `regex`
  as a dev-dependency.

## 5. Run the checks, look, and time

```sh
python <this skill>/scripts/check.py <dir>
```

It runs `cargo fmt --check`, clippy for wasm with `-D warnings`, the tests natively, the tests again
on a 32-bit target when one is installed, and the release wasm build. It prints one line per step,
with the end of a failing step's output, then where the `.wasm` is. Run it after each change, not
just at the end: clippy's default lints (such as `collapsible_if` with `let` chains, or `as_chunks`
over `chunks_exact`) are cheaper to fix one at a time. Fix everything it reports before saying the
plugin works.

**Look at what an image plugin draws.** The template's ignored `preview` test writes a `.ppm`
(`PREVIEW_INPUT`, optional `PREVIEW_VARIANT` and `PREVIEW_OUT`), and `scripts/ppm2png.py` turns it
into a PNG you can open. Tests can't tell a wrong-looking picture from a right one, and previews do
catch such flaws.

**Time the slowest case in wasm.** The templates have an ignored timing test; make its data as slow
for your format as you can, then:

```sh
python <this skill>/scripts/wasm_test.py <dir> time_ --ignored
```

It runs the tests compiled to wasm32-wasip1 under Node. Native runs are 1.5 to 3 times faster than
wasm, so a native timing near a budget proves nothing.

## Rules that bite

These come from building real plugins; each one passed the obvious tests and still failed.

- **`usize` is 32 bits in wasm.** Native tests run with 64 bits, so `index * len / parts` can wrap
  silently in BitPrism and never in `cargo test`. Do arithmetic on lengths and positions in `u64`,
  and let `check.py` run the 32-bit tests.
- **Cells of any size must read the same from any cell.** BitPrism may start rendering at any cell
  boundary, so a cell's length may depend only on bits from its own start onward. Cut with one
  function shared by `render` and `measure`. Cap every cell's length, idle and junk stretches too,
  so a 256 KiB `measure` chunk always holds a whole cell. Without `last`, return `None`
  ("might run on") instead of guessing. The `cells-any` template's tests check all of this; keep them.
- **A cell's second column sits at a fixed 100 px.** `Cell::with_detail` is drawn 100 px after the
  start of the cell, which fits a mnemonic like `mov`; a longer main text runs under it. For long
  texts, put notes in the main text instead. (Graph lines are laid out by width and don't have this
  problem.)
- **The edit prompt starts with the cell's text.** `encode` gets back whatever the user leaves of it,
  so make `encode` read what `render` writes. When replacing a cell, the new bits must be exactly as
  many as the old ones, so formats whose length depends on content (stuffing, varints) can mostly
  insert, not replace.
- **`image_size` runs while drawing, with 80 ms.** It gets the first 64 KiB. `NeedMore` can grow that
  to at most 1 MiB, and asking again without asking for more fails. So the size must be knowable from
  a header or from a capped prefix. Once drawn, the image's own size replaces the one guessed.
- **Images are scaled to the column's width.** A tall, narrow picture becomes enormous; keep images
  no taller than about four times their width. `Filter::Pixelated` keeps small images sharp,
  `Filter::Smooth` suits ones wider than the column. `Rgba8` with alpha 0 is drawn clear.
- **Budgets.** `render`, `encode`, `image_size` and `metadata` get 80 ms per call and 500 ms per 2 s;
  going over disables the plugin until it is reloaded. `measure`, `links`, `graph`, `image` and
  `text` get 5 s, the last two on up to 256 MiB with 1 GiB of memory. Keep the work linear in the
  input: read samples where they lie (`whole_bytes()` borrows), and where an exact answer would cost
  too much, bound it (a spectrogram can sample long audio; a histogram counts every byte, which is
  cheap).
- **Per-line work multiplies.** A text listing can have 100 000 lines and a graph 4096. Anything
  done per line (formatting, indentation, number conversion) runs that often, so keep it constant
  time: cut long arguments short, cap indentation, and never build text past `max_lines` or
  `max_line_chars`.
- **Clippy runs with `-D warnings` for wasm**, default lints only. An `#[expect(...)]` for a lint
  that does not fire is itself a warning, so don't add expectations for pedantic lints.

## Trying it in BitPrism

**Plugins › Load Plugin…** and pick the `.wasm`. BitPrism reloads it whenever the file changes and
the window regains focus, so rebuild and switch back to see changes. Problems show in the log (the
status bar's log button). If you cannot run BitPrism yourself, say so when you report: tests and
checks passing is not the same as having seen the plugin in the editor.
