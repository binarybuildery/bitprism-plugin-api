# BitPrism plugin API

Plugins add data types to BitPrism. A plugin reads bits and shows them as:

- cells: short text per value, like the built-in number types
- an image: a picture drawn across the data column
- lines of text: a report about the data, like a terminal
- a graph: boxes joined by arrows, like a disassembler's control flow

A plugin can also turn text the user types back into bits.

A plugin is a WebAssembly (`.wasm`) module that BitPrism runs in an [Extism](https://extism.org)
sandbox, with no access to files or the network. Any language with an Extism PDK works; this guide
uses Rust and the `plugin_api` crate.

## Examples

Each example is a complete plugin with tests.

| Example | Shows | Preview |
|---------|-------|---------|
| [`ip_address`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/ip_address) | IPv4 addresses | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/ip_address/screenshot.png" alt="ip_address in BitPrism" width="320"> |
| [`bit_runs`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_runs) | Runs of equal bits | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/bit_runs/screenshot.png" alt="bit_runs in BitPrism" width="320"> |
| [`can_frames`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/can_frames) | CAN bus frames decoded from the bus's bits | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/can_frames/preview.png" alt="can_frames in BitPrism" width="320"> |
| [`entropy_strip`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/entropy_strip) | The entropy of each block of data | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/entropy_strip/preview.png" alt="entropy_strip in BitPrism" width="320"> |
| [`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm) | PBM, PGM and PPM pictures | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/netpbm/screenshot.png" alt="netpbm in BitPrism" width="320"> |
| [`spectrogram`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/spectrogram) | Spectrograms of WAV files and raw samples | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/spectrogram/preview.png" alt="spectrogram in BitPrism" width="320"> |
| [`byte_map`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/byte_map) | Any data as a map of its bytes along a Hilbert curve | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/byte_map/preview.png" alt="byte_map in BitPrism" width="320"> |
| [`digraph`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/digraph) | Any data as a plot of neighbouring byte pairs | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/digraph/preview.png" alt="digraph in BitPrism" width="320"> |
| [`bit_planes`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_planes) | The eight bit planes of any data | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/bit_planes/preview.png" alt="bit_planes in BitPrism" width="320"> |
| [`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) | The output of a small Linux x86-64 program | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/run/screenshot.png" alt="run in BitPrism" width="320"> |

For AI agents, the bitprism-plugin-api repository has the
[`bitprism-plugin`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/.claude/skills/bitprism-plugin)
skill. It sets up a plugin that builds and passes its tests, lists the rules BitPrism holds plugins
to, and runs the same checks as that repository's CI. An agent working in a clone of that
repository finds it on its own. To use it elsewhere, copy the folder into your project's
`.claude/skills/`.

## Quick start

1. Add the WebAssembly target and create a library:

   ```sh
   rustup target add wasm32-wasip1
   cargo new --lib my_plugin
   ```

2. Replace `Cargo.toml` with:

   ```toml
   [package]
   name = "my_plugin"
   version = "0.1.0"
   edition = "2024"

   [workspace]

   [lib]
   crate-type = ["cdylib"]

   [dependencies]
   plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api", tag = "v1.2.0", features = ["plugin"] }
   ```

   The `plugin` feature provides `plugin_api::export!`; the tag pins a release (see
   [Versions](#versions)).

3. Write `src/lib.rs` (see [A first plugin](#a-first-plugin)).

4. Test and build:

   ```sh
   cargo test
   cargo build --target wasm32-wasip1 --release
   ```

5. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/my_plugin.wasm`.

BitPrism loads the plugin again at every start, and when its file has changed and the BitPrism
window gets focus back. So rebuild, switch back to BitPrism, and the new version runs.

## A first plugin

This plugin shows 24-bit numbers, little-endian (`LE`) or big-endian (`BE`), and lets the user type
new ones. A plugin is a type that implements `Plugin` plus one trait per capability; `export!` turns
those traits into the plugin's exports.

```rust
use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Encode, EncodeInput, EncodeOutput, Error, Metadata,
    Plugin, Render, RenderInput, ShownAs, Variant,
};

const CELL_BITS: u64 = 24;

pub struct U24;

plugin_api::export!(U24: Render, Encode);

impl Plugin for U24 {
    fn metadata() -> Metadata {
        let cells = || {
            ShownAs::Cells(
                Cells::fixed(CELL_BITS)
                    .sample_text("16777215")
                    .alignment(Alignment::Right),
            )
        };
        Metadata::with_variants(
            "U24",
            env!("CARGO_PKG_VERSION"),
            [Variant::new("LE", cells()), Variant::new("BE", cells())],
        )
        .input_format("0 to 16777215")
        .input_pattern("[0-9]{1,8}")
    }
}

fn big_endian(variant: Option<&str>) -> bool {
    variant == Some("BE")
}

impl Render for U24 {
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
        let big_endian = big_endian(input.variant.as_deref());
        let cells = (0..input.len().div_ceil(CELL_BITS))
            .map(|index| {
                let start = index * CELL_BITS;
                let bit_len = (input.len() - start).min(CELL_BITS);
                match input.read_bits(start, 24) {
                    Some(value) if big_endian => {
                        Cell::new(bit_len, (value.swap_bytes() >> 40).to_string())
                    }
                    Some(value) => Cell::new(bit_len, value.to_string()),
                    None => Cell::new(bit_len, "?").colored(Color::Muted),
                }
            })
            .collect();
        Ok(cells)
    }
}

impl Encode for U24 {
    fn encode(input: EncodeInput) -> Result<EncodeOutput, Error> {
        let text = input.text.trim();
        let value: u32 = text
            .parse()
            .map_err(|_| format!("not a number: {text:?}"))?;
        if value >= 1 << 24 {
            return Err(format!("{value} does not fit in 24 bits").into());
        }
        let [lo, mid, hi, _] = value.to_le_bytes();
        let bytes = if big_endian(input.variant.as_deref()) {
            vec![hi, mid, lo]
        } else {
            vec![lo, mid, hi]
        };
        Ok(EncodeOutput::new(bytes, CELL_BITS))
    }
}
```

List exactly the traits you implement in `export!`: BitPrism decides what a plugin can do from the
exports it finds.

In other languages, `metadata` takes nothing and returns JSON. Every other export takes and returns
[msgpack](https://msgpack.org) maps keyed by field name, never by position, so newer versions of
BitPrism can add fields without breaking plugins. Errors are Extism call errors.

## Exports

Only `Plugin` is required. Every method except `metadata` returns `Result<_, plugin_api::Error>`
(see [Errors](#errors)).

| Trait     | Export       | Input            | Output         | Used for |
|-----------|--------------|------------------|----------------|----------|
| `Plugin`  | `metadata`   | none             | `Metadata`     | every plugin |
| `Render`  | `render`     | `RenderInput`    | `Vec<Cell>`    | [cells](#cells) |
| `Encode`  | `encode`     | `EncodeInput`    | `EncodeOutput` | [typing values](#typing-values) (optional) |
| `Measure` | `measure`    | `ScanInput`      | `Vec<u64>`     | [scans](#scans) (optional) |
| `Links`   | `links`      | `ScanInput`      | `LinksOutput`  | [scans](#scans) (optional) |
| `Images`  | `image_size` | `ImageSizeInput` | `ImageSize`    | [images](#images) |
|           | `image`      | `ImageInput`     | `ImageOutput`  | |
| `Text`    | `text`       | `TextInput`      | `TextOutput`   | [lines of text](#text) |
| `Graph`   | `graph`      | `GraphInput`     | `GraphOutput`  | [graphs](#graphs) |

Every answer must depend only on its input: BitPrism caches it until the bits change or the plugin
is reloaded.

## Metadata

Build metadata with `Metadata::new(name, version, shown_as)` for a plugin with one type, or
`Metadata::with_variants(name, version, variants)` for several (see [Variants](#variants)).

| Field           | Set with               | Meaning |
|-----------------|------------------------|---------|
| `api_version`   | `new`, `with_variants` | The protocol version, `API_VERSION`; see [Versions](#versions). |
| `name`          | `new`, `with_variants` | Shown in the menus; unique among loaded plugins. Keep it stable: data is stored by it. |
| `version`       | `new`, `with_variants` | Shown when another file with the same plugin name would replace this one. |
| `shown_as`      | `new`                  | How the type is shown; see [Shown as](#shown-as). |
| `variants`      | `with_variants`        | Several types from one plugin; see [Variants](#variants). |
| `key`           | `.key('x')`            | Default key after the conversion prefix (`c x` in Vim, `ctrl+t x` in Standard): one printable ASCII character. Plugins without variants only. |
| `input_format`  | `.input_format(…)`     | What a typed value looks like; see [Typing values](#typing-values). |
| `input_pattern` | `.input_pattern(…)`    | A regex typed values must match; see [Typing values](#typing-values). |

Every type is also a keymap action under **Settings › Keymap › Conversions**; `key` only sets its
default binding. If another action already has that key, BitPrism warns when the plugin loads, and
a built-in action keeps the key. Rebind one of them in **Settings › Keymap**.

BitPrism refuses to load a plugin whose metadata has unknown JSON fields or breaks a rule, such as
a plugin with variants that also sets `shown_as`. `check::metadata` finds broken metadata in tests.

## Shown as

| `ShownAs`      | JSON                                           | Requires |
|----------------|------------------------------------------------|----------|
| `Cells(Cells)` | `"shown_as": {"cells": {"bits_per_cell": 32}}` | `Render` |
| `Image`        | `"shown_as": "image"`                          | `Images` |
| `Text`         | `"shown_as": "text"`                           | `Text`   |
| `Graph`        | `"shown_as": "graph"`                          | `Graph`  |

`Cells` describes the cells:

| Field           | Set with             | Meaning |
|-----------------|----------------------|---------|
| `bits_per_cell` | `Cells::fixed(bits)` | Bits per cell, at most 65536 (`check::MAX_BITS_PER_CELL`). |
|                 | `Cells::any_size()`  | `0`: cells of any size, one per row. |
| `sample_text`   | `.sample_text(…)`    | The widest text a cell shows; BitPrism measures it to size the cells. |
| `full_width`    | `.full_width()`      | Each cell takes a whole row. |
| `alignment`     | `.alignment(…)`      | `Left`, `Center` (default) or `Right`. |

Changing `bits_per_cell` breaks data already typed with the old size. If the size must change, give
the plugin a new name.

## Variants

`Metadata::with_variants` adds several types from one plugin, named `plugin variant` (such as
`U24 LE`) and grouped in a submenu. Every input carries the `variant` it is for, `None` for plugins
without variants. Data keeps its variant across plugin versions as long as the name stays the same.

| Field      | Set with    | Meaning |
|------------|-------------|---------|
| `name`     | `new`       | Unique within the plugin. |
| `shown_as` | `new`       | How this variant is shown; variants of one plugin may differ. |
| `group`    | `.group(…)` | A submenu inside the plugin's submenu, such as `x86`. |
| `key`      | `.key('x')` | A default key for this variant. |

A plugin with variants sets neither `shown_as` nor `key` itself.

## How bits arrive

Every input but `EncodeInput` carries its data in `bits`, packed lowest bit first: bit `i` is bit
`i % 8` of byte `i / 8`. `bit_count` is the number of real bits; unused bits of the last byte are
zero. `base_bit_addr` is the position of the first bit in the file. Data that does not start on a
byte boundary is shifted so that its first bit is bit 0.

These inputs implement the `Bits` trait, so you rarely read `bits` directly:

| Method                    | Returns |
|---------------------------|---------|
| `len()`, `is_empty()`     | `bit_count`, and whether it is 0 |
| `start()`                 | `base_bit_addr` |
| `bit(i)`                  | bit `i`, or `None` past the end |
| `read_bits(start, count)` | up to 64 bits as a number, the first bit lowest; `None` past the end |
| `whole_bytes()`           | the complete bytes, without a partial last byte |
| `byte_aligned()`          | whether the data starts on a byte boundary in the file |

`EncodeOutput::bytes` uses the same packing.

## Cells

With fixed-size cells (`Cells::fixed`), `render` receives whole cells; only the last cell of the
data may be shorter. Return exactly one `Cell` per cell, each with its `bit_len`. Show what you can
of a short cell, such as a dimmed `?`.

With cells of any size (`Cells::any_size`), `render` receives a stretch of bits and returns cells
whose `bit_len`s add up to exactly that length. BitPrism may start rendering at any cell boundary,
so a cell must read the same on its own as after the cells before it.

Cells that break these rules show a warning sign, and the reason is logged; `check::cells` tests
them.

`Cell::colored` picks a theme color, readable in light and dark mode: `Muted`, `Info`, `Success`,
`Caution`, `Critical`, `Keyword` (like an instruction name), or `Series(n)`, one of 16 distinct
colors for telling values apart. `Cell::with_detail` adds a second column after the main text,
such as an instruction's operands.

## Scans

Two optional exports read long data in the background, with up to 5 seconds per call. Each receives
a `ScanInput`: a chunk of bits, and `last`, set when the chunk reaches the end of the data. Any
other chunk may end inside a cell. Data longer than one chunk (256 KiB for `measure`, 64 KiB for
`links`) is scanned as a cancellable job with progress in the status bar. Data under 16 KiB is
measured while drawing, in one call with the [drawing limits](#limits).

`measure` lays out large data of cells of any size without rendering all of it. Return each
cell's `bit_len`, in order, exactly as `render` cuts them (`check::same_cuts`). Unless `last` is
set, stop before a cell that might run past the chunk, but return at least one; the next chunk
starts where you stopped. Without `measure`, BitPrism renders to find the cells.

`links` finds where cells point, such as a jump to its target, for the References column and
Follow Pointer. Return each `Link::new(source, target)` as bit positions in the file, and
`consumed_bits`: how far you read, more than 0, and all of the chunk when `last` is set. Each
`source` must lie inside the bits you read. The next chunk starts where you stopped. Targets
outside the file are dropped.

## Images

A type shown as `ShownAs::Image` is a picture across the data column, scaled to its width. BitPrism
only requests images it is showing. See the
[`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm) example.

`image_size` reserves room before the picture exists. It runs while drawing, with the
[drawing limits](#limits), and receives the first 64 KiB of the data, with `last` set when that is
all of it. The Data Types pane also calls it on at most the first 1 KiB of the selection, with
`last` unset. Return:

- `ImageSize::Known { width, height }`
- `NeedMore { bit_count }`: the size is further in; BitPrism asks again with that many bits, up to
  1 MiB in total
- `Invalid { reason }`: the data is not a picture; the row shows the reason

`image` draws in the background. It receives all of the data (up to 256 MiB), `max_width`
(4096) and `max_pixels` (32 megapixels). Return
`ImageOutput::Image(Image::new(width, height, format, pixels))`, or `Invalid { reason }`:

- `pixels`: row by row from the top left, with no padding
- `format`: `PixelFormat::Rgba8`, `Rgb8` or `Gray8`
- `.filter(…)`: `Filter::Smooth` (default) blends pixels when scaling; `Pixelated` keeps them
  sharp, for pixel art and charts

Images wider than `max_width` may be scaled down. Images with more than `max_pixels` pixels, or with
the wrong number of pixels for their size, are refused (`check::image`).

## Text

A type shown as `ShownAs::Text` is lines of text the plugin writes about the data, such as what a
program prints in the
[`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) example.
BitPrism only requests text it is showing.

`text` runs in the background. It receives all of the data (up to 256 MiB), `max_lines` (100 000)
and `max_line_chars` (1024). Return `TextOutput::Lines`, or `Invalid { reason }`:

- `TextLine::new(text)` makes a line of one span, `TextLine::from_spans(spans)` one of several.
- `TextSpan::new(text)` makes a span; `.colored(color)` colors a span or line, with the cell colors.

Each line takes one row in the editor font and is cut off at the edge of the column, so wrap long
lines yourself. Lines and characters beyond the maximums are dropped. A tab advances to the next
multiple of eight columns; other control characters are dropped.

## Graphs

A type shown as `ShownAs::Graph` is a control-flow graph: boxes of lines joined by arrows, which the
user can pan, zoom and rearrange. `graph` runs in the background and receives the first 64 KiB of
the data and `max_lines` (4096). The Data Types pane also calls it while drawing, on at most the
first 1 KiB of the selection, with the [drawing limits](#limits). Return
`GraphOutput::new(blocks, edges, end_bit_addr)`:

- `blocks`: the boxes, in address order, each entered only at its first line. `Block::new(lines)`
  takes `Line::new(bit_addr, text)`s, each at its own bit, with an optional `.with_detail(…)`
  column, such as a mnemonic and its operands.
- `edges`: `Edge::new(from, to, kind)` between block indices. `Taken` and `NotTaken` leave a
  conditional branch, `Jump` an unconditional one, and `Fallthrough` runs into the next block.
- `end_bit_addr`: the bit address right after the last line.

Lines must lie inside the input, in order, each at its own bit, with at least one per block and
at most `max_lines` in all. The graph may have at most 4 edges for each of its lines
(`check::EDGES_PER_LINE`). Otherwise no graph is shown (`check::graph`).
Edges to missing blocks are dropped. A graph that ends before the data does is shown cut off.

## Typing values

With `Encode`, replacing or inserting a cell opens a prompt; when replacing, it starts with the
cell's text. `encode` turns the text into bits. When replacing a cell, it must return exactly as
many bits as the cell holds, and `bit_count` must fit in `bytes` (`check::encoded`). Return `Err` to
reject the text; the message shows under the prompt. Without `Encode`, the type is read-only.

Two optional metadata fields guide the user and require `Encode`:

- `input_format` is shown under the prompt, and as placeholder text when replacing.
- `input_pattern` is a [`regex`](https://docs.rs/regex) the whole text must match. Keystrokes that
  make a match impossible are refused. An invalid pattern stops the plugin from loading.

`encode` must still validate the value: a pattern cannot tell that `999.1.1.1` is out of range.

## Errors

Return `Err` only for bugs; data in another format is a normal answer:

- The data is not your format: return `Invalid { reason }` from `image_size`, `image` and `text`,
  or cells that say so from `render`.
- The plugin failed: return `Err`. BitPrism logs it and shows a warning sign on the row. Answers
  that break the rules (see [Testing](#testing)) are treated the same way.
- The user typed an invalid value: `encode` returns `Err`, shown under the prompt.

`?` converts any error type; `Err("…".into())` or `Err(format!(…).into())` returns a message.

## Testing

Outside WebAssembly, `export!` writes no exports, so `cargo test` calls the traits directly. Build
inputs with `new` and setters; they start at bit 0, with no variant and no limits until set:

```rust
let input = RenderInput::new(bits, bit_count).at(base_bit_addr).variant("LE");
```

`plugin_api::check` implements every rule BitPrism applies to answers, so tests find broken
answers before BitPrism does. Each check returns `Err` with the reason.

| Check                                                    | Verifies |
|----------------------------------------------------------|----------|
| `check::plugin::<MyPlugin>()`                            | the metadata, and that `export!` lists the traits it needs |
| `check::metadata(&metadata)`                             | names, `shown_as`, keys, cell sizes |
| `check::exports(&metadata, exists)`                      | every way of showing has its exports; typing hints have `encode` |
| `check::cells(&cells, bit_count, bits_per_cell)`         | `render` covers exactly the bits, each cell the right size |
| `check::measured(&lengths, bit_count, last)`             | `measure` reads some of the chunk and stays inside it, all of it when `last` |
| `check::same_cuts(&lengths, &cells)`                     | `measure` cuts as `render` does |
| `check::links(&output, base_bit_addr, bit_count, last)`  | `links` reads some of the chunk and links only from where it read |
| `check::graph(&output, base_bit_addr, bit_count, max_lines)` | lines, blocks and edges |
| `check::encoded(&output)`                                | `encode`'s bits fit in its bytes |
| `check::image_size(width, height, max_pixels)`           | an `image_size` answer |
| `check::image(&image, max_pixels)`                       | an image's size and pixel count |

Tests for the first plugin:

```rust
#[cfg(test)]
mod tests {
    use plugin_api::check;

    use super::*;

    fn render(bits: &[u8], bit_count: u64, variant: &str) -> Vec<Cell> {
        let cells = U24::render(RenderInput::new(bits, bit_count).variant(variant)).unwrap();
        check::cells(&cells, bit_count, CELL_BITS).unwrap();
        cells
    }

    #[test]
    fn exports_what_its_metadata_shows() {
        check::plugin::<U24>().unwrap();
    }

    #[test]
    fn renders_whole_cells_and_a_short_last_one() {
        let texts: Vec<_> = render(&[1, 0, 0, 0, 0, 1, 7], 56, "BE")
            .into_iter()
            .map(|cell| cell.text)
            .collect();
        assert_eq!(texts, ["65536", "1", "?"]);
    }

    #[test]
    fn encodes_in_the_variant_byte_order() {
        let input = EncodeInput::new("65536").variant("LE");
        assert_eq!(U24::encode(input).unwrap().bytes, [0, 0, 1]);
    }
}
```

## Limits

| Calls | Time | Memory | When a call takes too long |
|-------|------|--------|----------------------------|
| `metadata`, when the plugin loads | 80 ms | 64 MiB | the plugin does not load |
| While drawing: `render`, `encode`, `image_size`, `measure` on data under 16 KiB, `graph` in the Data Types pane | 80 ms per call, 500 ms per 2 s in all | 64 MiB | the plugin is disabled until reloaded |
| `measure` in the background | 5 s | 64 MiB | that chunk shows as bytes |
| `links` | 5 s | 64 MiB | the scan stops; links found so far stay |
| `graph` in the background | 5 s | 64 MiB | no graph is shown |
| `image`, `text` | 5 s | 1 GiB | the row shows why |

A call that runs out of memory fails like one that returns `Err`.

## Logging

`plugin_api::log::{info, warn, error}!` take `format!` arguments and write to BitPrism's log (the
status bar's log button, or `:messages`), prefixed with the plugin's name. `debug!` and `trace!` are
dropped. In tests, all five print to stderr.

## Versions

- Releases of `plugin_api` follow semantic versioning and are tagged `vX.Y.Z`. Minor releases add
  helpers without breaking code; major releases may break it. Protocol changes only ship in major
  releases.
- The protocol version, `API_VERSION`, is what a plugin reports as `api_version`. BitPrism loads
  plugins of its own protocol version and older ones it still supports; a newer plugin needs a newer
  BitPrism.

Pin a release with `tag` in `Cargo.toml`. Tags never move, so `cargo update` never changes your
plugin's protocol version. To upgrade, change the tag and fix what the compiler and tests report.

| Release | `api_version` | Changes |
|---------|---------------|---------|
| 1.2.0 | 1 | `check::measured` and `check::links` refuse a chunk read to nothing; `Broken::ImageSize` |
| 1.1.0 | 1 | `check::Exported` documented; `check::exports` refuses typing hints without `encode` |
| 1.0.0 | 1 | First release |

## Plugins that come with BitPrism

BitPrism comes with two plugins, Asm and Images, in a `plugins` folder next to the program (in
the app bundle's `Resources` on macOS). Each is installed once, on the first start that finds it,
and is a normal plugin from then on: uninstalling removes it for good.

## License

The `plugin_api` crate and the examples are licensed under either the MIT license or the Apache
License 2.0, at your option. Your plugins may use any license.
