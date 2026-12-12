# Writing a plugin

A plugin adds your own data type to BitPrism. It reads bits and shows them as one of:

- **cells**: short text per value, like the built-in number types
- **a graph**: boxes joined by arrows, like a disassembler's control flow
- **an image**
- **lines of text**, like a terminal

A plugin can also turn text the user types back into bits.

A plugin is a WebAssembly (`.wasm`) file. BitPrism runs it in a sandbox with
[Extism](https://extism.org): it cannot touch your files or the network. Any language with an Extism
PDK works; this guide uses Rust.

## Examples

The [plugin API repository](https://github.com/binarybuildery/bitprism-plugin-api) has the
`plugin_api` crate and example plugins. Each is complete and has tests:

| Example | What it shows | Preview |
|---------|---------------|---------|
| [`ip_address`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/ip_address) | IPv4 addresses | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/ip_address/screenshot.png" alt="ip_address in BitPrism" width="320"> |
| [`bit_runs`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_runs) | runs of equal bits | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/bit_runs/screenshot.png" alt="bit_runs in BitPrism" width="320"> |
| [`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm) | PBM, PGM and PPM pictures (try it on `samples/gradient.ppm`) | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/netpbm/screenshot.png" alt="netpbm in BitPrism" width="320"> |
| [`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) | the output of a small Linux x86-64 program it runs | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/run/screenshot.png" alt="run in BitPrism" width="320"> |
| [`can_frames`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/can_frames) | CAN bus frames from the bus's bits (try it on `samples/bus.bin`) | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/can_frames/preview.png" alt="can_frames in BitPrism" width="320"> |
| [`byte_map`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/byte_map) | any data as a map of its bytes along a Hilbert curve | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/byte_map/preview.png" alt="byte_map in BitPrism" width="320"> |
| [`spectrogram`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/spectrogram) | the spectrogram of WAV files and raw samples (try it on `samples/chirp.wav`) | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/spectrogram/preview.png" alt="spectrogram in BitPrism" width="320"> |
| [`entropy_strip`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/entropy_strip) | the entropy of each block of any data, in bands from flat to random (try it on `samples/blocks.bin`) | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/entropy_strip/preview.png" alt="entropy_strip in BitPrism" width="320"> |
| [`digraph`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/digraph) | any data as a square of its neighbouring byte pairs | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/digraph/preview.png" alt="digraph in BitPrism" width="320"> |
| [`bit_planes`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_planes) | the eight bit planes of any data, as wide as its records (try it on `samples/records.bin`) | <img src="https://raw.githubusercontent.com/binarybuildery/bitprism-plugin-api/main/examples/bit_planes/preview.png" alt="bit_planes in BitPrism" width="320"> |

The plugins that come with BitPrism use the same API: `asm` (a disassembler) for scans and graphs,
and `images` (BMP, PNG, JPEG and more) for images.

**With an AI agent**: the repository's
[`.claude/skills/bitprism-plugin`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/.claude/skills/bitprism-plugin)
skill makes a plugin that already builds and passes its tests, lists the rules BitPrism holds plugins
to, and runs the same checks as CI. Agents working in a clone of the repository find it on their own.
To use it in your own project, copy the folder into the project's `.claude/skills/`.

## Quick start

1. Get the WebAssembly target and make a library:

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

   The `plugin` feature gives you `plugin_api::export!`. `tag = "v1.2.0"` pins the release (see
   [Versions](#versions)).

3. Write `src/lib.rs` (see [A first plugin](#a-first-plugin)).

4. Test and build:

   ```sh
   cargo test                                      # runs on your machine
   cargo build --target wasm32-wasip1 --release    # makes target/wasm32-wasip1/release/my_plugin.wasm
   ```

5. In BitPrism, choose **Plugins › Load Plugin…** and pick the `.wasm` file.

BitPrism loads the plugin again at every start. It also reloads it when the file changes and you
switch back to BitPrism: rebuild, switch back, and the new version is live. Loading a plugin with a
name already in use from another file asks before replacing it.

## A first plugin

This plugin shows 24-bit numbers, as little-endian (`LE`) or big-endian (`BE`), and lets the user
type new ones. A plugin is a type that implements `Plugin`, plus one trait for each thing it can
do. `export!` turns those traits into the plugin's exports.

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

Outside WebAssembly, `export!` writes nothing, so `cargo test` calls the traits directly (see
[Testing](#testing)).

Name exactly the traits you implement in `export!`: BitPrism decides what a plugin can do from the
exports it finds.

**Other languages**: `metadata` takes nothing and returns JSON. Every other export takes and
returns [msgpack](https://msgpack.org) maps with field names, never fields by position, so a newer
BitPrism can add fields without breaking your plugin. An error is the call's Extism error. In Rust,
`export!` does all of this.

## Exports

These are the traits a plugin can implement, and the exports each makes. Only `Plugin` is always
needed. Every method but `metadata` returns `Result<_, plugin_api::Error>` (see
[Errors](#errors)).

| Trait     | Export       | Gets             | Returns        | Needed for              |
|-----------|--------------|------------------|----------------|-------------------------|
| `Plugin`  | `metadata`   | nothing          | `Metadata`     | every plugin            |
| `Render`  | `render`     | `RenderInput`    | `Vec<Cell>`    | [cells](#cells)         |
| `Encode`  | `encode`     | `EncodeInput`    | `EncodeOutput` | [typing values](#typing-values) (optional) |
| `Measure` | `measure`    | `ScanInput`      | `Vec<u64>`     | [scans](#scans) (optional) |
| `Links`   | `links`      | `ScanInput`      | `LinksOutput`  | [scans](#scans) (optional) |
| `Graph`   | `graph`      | `GraphInput`     | `GraphOutput`  | [graphs](#graphs)       |
| `Images`  | `image_size` | `ImageSizeInput` | `ImageSize`    | [images](#images)       |
|           | `image`      | `ImageInput`     | `ImageOutput`  |                         |
| `Text`    | `text`       | `TextInput`      | `TextOutput`   | [lines of text](#text)  |

Everything an export returns must depend only on its input. BitPrism keeps the result until those
bits change or the plugin is reloaded.

## Metadata

`metadata` describes the plugin. Build it with `Metadata::new(name, version, shown_as)` for a
plugin that adds one type, or `Metadata::with_variants(name, version, variants)` for several (see
[Variants](#variants)). Both set `api_version` to the crate's `API_VERSION`.

| Field           | Set with            | Meaning |
|-----------------|---------------------|---------|
| `api_version`   | `new`, `with_variants` | Always `API_VERSION` (`1` in JSON). See [Versions](#versions). |
| `name`          | `new`, `with_variants` | Shown in the menus. No two loaded plugins may share it. Keep it the same across versions, so data typed with it keeps working. |
| `version`       | `new`, `with_variants` | Shown when a newer copy of the plugin is about to replace this one. |
| `shown_as`      | `new`               | How the type is shown; see [Shown as](#shown-as). |
| `variants`      | `with_variants`     | Several types from one plugin; see [Variants](#variants). |
| `key`           | `.key('x')`         | A default key for the type, pressed after the conversion prefix (`c x` in Vim, `ctrl+t x` in Standard). One printable ASCII character. Only for plugins without variants. |
| `input_format`  | `.input_format(…)`  | What a typed value looks like, such as `a.b.c.d`. See [Typing values](#typing-values). |
| `input_pattern` | `.input_pattern(…)` | A regex a typed value must match. See [Typing values](#typing-values). |

In JSON, a field BitPrism does not know is an error, so a typo shows up when the plugin loads. So
does metadata that breaks a rule, such as a plugin with variants that also sets `shown_as`;
`check::metadata` finds those in a test (see [Testing](#testing)).

## Shown as

`ShownAs` says how a type is shown, and so which traits it needs:

| `ShownAs`         | JSON                                     | Needs    |
|-------------------|------------------------------------------|----------|
| `Cells(Cells)`    | `"shown_as": {"cells": {"bits_per_cell": 32}}` | `Render` |
| `Graph`           | `"shown_as": "graph"`                    | `Graph`  |
| `Image`           | `"shown_as": "image"`                    | `Images` |
| `Text`            | `"shown_as": "text"`                     | `Text`   |

`Cells` describes the cells:

| Field           | Set with                | Meaning |
|-----------------|-------------------------|---------|
| `bits_per_cell` | `Cells::fixed(bits)`    | Size of each cell in bits, at most 65536 (`check::MAX_BITS_PER_CELL`). |
|                 | `Cells::any_size()`     | `0`: cells of any size, one cell per row. |
| `sample_text`   | `.sample_text(…)`       | The widest text a cell can show. BitPrism measures it to size the cells. Optional. |
| `full_width`    | `.full_width()`         | Each cell takes a whole row. |
| `alignment`     | `.alignment(…)`         | `Left`, `Center` (default) or `Right`. |

Changing `bits_per_cell` in a new version breaks data already typed with the old size: it shows an
error until retyped. If the size must change, give the plugin a new name.

## Variants

With `Metadata::with_variants`, one plugin adds several types, named `plugin variant` (such as
`U24 LE` and `U24 BE`). They sit in the type menus under a submenu with the plugin's name. Every
call says which variant it is for in its input's `variant` field; it is `None` for a plugin without
variants. Data keeps its variant across plugin versions as long as the variant's name stays the
same.

Each variant is `Variant::new(name, shown_as)`, so variants of one plugin can be shown in different
ways: the `asm` plugin shows each architecture as cells and as a graph.

| Variant field | Set with      | Meaning |
|---------------|---------------|---------|
| `name`        | `new`         | No two variants of the plugin may share it. |
| `shown_as`    | `new`         | How this variant is shown; see [Shown as](#shown-as). |
| `group`       | `.group(…)`   | A submenu for the variant inside the plugin's submenu, such as `x86`. Optional. |
| `key`         | `.key('x')`   | Like the plugin's `key`, for this variant. Optional. |

With variants, the plugin itself has no `shown_as` and no `key`.

## Keys

Every type a plugin adds is a keymap action. It is listed under **Settings › Keymap › Conversions**
and can be bound like any other. `key` only sets its default key. If BitPrism or another plugin
already uses that key, BitPrism says so when the plugin loads, and a built-in binding keeps it. The
user can rebind either.

## How bits arrive

Inputs carry the data in `bits`, as bytes. Bits are packed lowest first: bit `i` is bit `i % 8` of
byte `i / 8`. For data that starts at a whole byte, that is simply the file's bytes. `bit_count` says
how many bits are real; the unused bits of the last byte are zero. `base_bit_addr` is where the first
bit sits in the file.

Every input with bits implements the `Bits` trait (`use plugin_api::Bits`), so you rarely touch
`bits` yourself:

| Method                   | Gives |
|--------------------------|-------|
| `len()`                  | `bit_count` |
| `start()`                | `base_bit_addr` |
| `bit(i)`                 | bit `i`, or `None` past the last |
| `read_bits(start, count)` | `count` bits (at most 64) from `start` as a number, the first bit the lowest; `None` if they run past the last bit |
| `whole_bytes()`          | the bytes all of whose bits are the input's, without a partial last byte |
| `byte_aligned()`         | the bits start on a byte boundary in the file, so `whole_bytes()` are the file's bytes |
| `is_empty()`             | there are no bits |

`EncodeOutput::bytes` is packed the same way.

## Cells

`render` turns bits into cells.

**Cells of a fixed size** (`Cells::fixed`): `render` gets whole cells, except that the last one at
the end of the typed data may be shorter. Return exactly one `Cell` per cell, each with that cell's
`bit_len`. For a short cell, show what you can (the example shows `?`).

**Cells of any size** (`Cells::any_size`): `render` gets a stretch of bits and returns cells whose
`bit_len`s add up to exactly that many bits. BitPrism may later start at any cell, so each cell must
read the same on its own as after the cells before it.

If the cells break these rules, the row shows a warning sign and the reason goes to the log once.
`check::cells` tests them (see [Testing](#testing)).

**Colors**: `Cell::colored` colors a cell's text from the theme, so it stays readable in light and
dark mode: `Color::Muted`, `Info`, `Success`, `Caution`, `Critical`, `Keyword` (like an instruction
name), or `Series(n)`, one of 16 different colors for telling values apart.

**Second column**: `Cell::with_detail` adds text after the main text, such as an instruction's
operands after its name. It is shown in the normal text color.

## Scans

Two optional exports read long stretches of data in the background. Each call may take 5 seconds,
and they do not slow down drawing. Both get a `ScanInput`: a chunk of bits, and `last`, which is set
when the chunk reaches the end of the typed data. Any other chunk may end in the middle of a cell.

Data longer than one chunk (256 KiB for `measure`, 64 KiB for `links`) is scanned as a job: the
status bar shows its progress, edits wait for it, and the user can cancel it. Data under 16 KiB is
measured while drawing instead, in one call with the [drawing limits](#limits).

**`measure`** is for cells of any size. Return the `bit_len` of each cell `render` would make, in
order. Unless `last` is set, stop before a cell that might run past the chunk, but return at least
one; the next chunk starts where you stopped. BitPrism uses it to lay out large data without rendering all of it. The lengths
must match `render` exactly (`check::same_cuts` tests it). Without `measure`, BitPrism renders to
find them.

**`links`** finds where cells point, such as a jump to its target. Return each
`Link::new(source, target)` as bit positions in the file, with `source` inside the chunk, and
`consumed_bits`: how far you read, more than 0. The next chunk starts there. Links show in the Pointer column and
work with Follow Pointer. Targets outside the file are dropped.

## Graphs

A type shown as `ShownAs::Graph` is drawn as a control-flow graph: boxes of lines joined by arrows,
which the user can pan, zoom and drag. The plugin must implement `Graph`. It runs in the background,
like a scan. The Data Types preview also calls it for a short selection, to show how many boxes and
arrows it has.

`graph` gets a `GraphInput`: the first bits of the typed data, at most 64 KiB, and `max_lines`
(4096). Return `GraphOutput::new(blocks, edges, end_bit_addr)`:

- `blocks`: the boxes, in address order. Each (`Block::new(lines)`) is only entered at its first
  line. A `Line::new(bit_addr, text)` has the file position of its first bit, its text, and an
  optional `with_detail` column, like a mnemonic and its operands.
- `edges`: the arrows between blocks (`Edge::new(from, to, kind)`), by their index in `blocks`. `Taken` and `NotTaken` are the two
  ways out of a conditional branch, `Jump` an unconditional one, `Fallthrough` running on into the
  next block.
- `end_bit_addr`: just past the last line.

Lines must lie inside the bits given and be in order, each at a bit of its own, every block needs at least one line, and there
may be at most `max_lines` lines and 4 edges per line (`check::EDGES_PER_LINE`). Otherwise the graph
is refused and none is shown (`check::graph` tests it). Edges to a block that does not exist are
left out without a word. A graph that stops before the end of the data is shown cut off.

## Images

A type shown as `ShownAs::Image` is drawn as a picture across the data column, scaled to fit its
width. The plugin must implement `Images`, which exports `image_size` and `image`. The
[`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm) example
is a complete one. BitPrism only asks for images it is showing; a folded one waits until it is
unfolded.

**`image_size`** tells BitPrism how much room to make before the picture exists. It runs while
drawing, with the [drawing limits](#limits). It gets an `ImageSizeInput`: the first 64 KiB of the
data, and `last`, set when that is all of it. Return one of:

- `ImageSize::Known { width, height }`
- `NeedMore { bit_count }`: the size is further in; BitPrism asks again with that many bits, up to
  1 MiB
- `Invalid { reason }`: there is no picture here; the row shows the reason

**`image`** draws the picture in the background. It gets an `ImageInput`: all of the data (at most
256 MiB), `max_width` (4096) and `max_pixels` (32 Mi). Return
`ImageOutput::Image(Image::new(width, height, format, pixels))`:

- `pixels`: row by row from the top left, no gaps between rows
- `format`: `PixelFormat::Rgba8`, `Rgb8` or `Gray8`
- `.filter(…)`: `Filter::Smooth` (default) blends pixels when scaling; `Pixelated` keeps each a
  sharp square, for pixel art and charts

Or return `Invalid { reason }` when there is no picture. An image wider than `max_width` may be
scaled down. One with more than `max_pixels` pixels, or with the wrong number of pixels for its
size, is refused (`check::image` tests it).

An image can show anything, not only picture files: a plugin can draw a chart of the values it reads.

## Text

A type shown as `ShownAs::Text` shows lines of text the plugin writes about the data, such as what a
program prints when the
[`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) example runs
it. The plugin must implement `Text`. Each line takes one row, in the editor's font, and is cut off
at the edge of the data column, so wrap long lines yourself. BitPrism only asks for text it is
showing; until it arrives, the data takes one row.

`text` runs in the background. It gets a `TextInput`: all of the data (at most 256 MiB),
`max_lines` (100 000) and `max_line_chars` (1024). Return `TextOutput::Lines`: each `TextLine` is a
list of `TextSpan`s, each with `text` and an optional `color` (the same colors as cells).
`TextLine::new(text)` makes a line of one span, `TextLine::from_spans(spans)` one of several,
`TextSpan::new(text)` one span, and `.colored(color)` colors either. Lines and characters past the maximums are left out. A tab moves to the next
multiple of eight columns; other control characters are dropped. Return `Invalid { reason }` when
there is nothing to write; the row shows the reason. The Data Types preview does not run `text`.

## Typing values

With `Encode` implemented, editing or inserting on a cell of this type opens a text prompt. The text
goes to `encode`, and the bits it returns are written. When replacing a cell, they must be exactly
as many bits as the cell, and `bit_count` must fit in `bytes` (`check::encoded` tests it). The
prompt starts with the cell's current text. Return an error to reject the text; the message shows
under the prompt. Without `encode`, the type is read-only.

Two optional metadata fields help the user type, and need `Encode`:

- `input_format` is shown under the prompt, and as its placeholder text when replacing.
- `input_pattern` is a [`regex`](https://docs.rs/regex) the whole text must match. A key that makes a
  match impossible is refused (deleting always works), and the prompt only accepts a full match. A
  broken pattern stops the plugin from loading.

`encode` must still check the value itself: the pattern cannot tell that `999.1.1.1` is out of range.

## Errors

Every trait method but `metadata` returns `Result<_, plugin_api::Error>`, any error boxed: `?`
takes any error type, and `Err("…".into())` or `Err(format!(…).into())` a message. What to return
depends on what went wrong:

- **The bits are not your format.** That is an answer, not an error. `image_size`, `image` and
  `text` return `Invalid { reason }`, and the row shows the reason. `render` returns cells that say
  so, such as a dimmed `?`.
- **Your plugin failed.** Return `Err`. It is a bug in the plugin: BitPrism writes it to the log and
  shows a warning sign on the row. An answer that breaks the rules (see [Testing](#testing)) is
  treated the same way.
- **The user typed something that is no value.** `encode` returns `Err`; the message shows under
  the prompt. This is the one `Err` that is not a bug.

Graph edges that name no block are left out without a word.

## Testing

Outside WebAssembly, `export!` writes nothing, so `cargo test` runs on your machine and calls the
traits directly. Build inputs with `new` and their setters, such as
`RenderInput::new(bits, bit_count).at(base_bit_addr).variant("LE")`; an input starts at bit 0, for
no variant, with no limits until you set them (`.last(true)`, `.max_lines(n)`, …). Inputs and
answers can't be written as struct literals, so a field a later release adds breaks no plugin.

`plugin_api::check` holds every rule BitPrism holds answers to, so a test can find a broken answer
before BitPrism does:

| Check                                              | For |
|----------------------------------------------------|-----|
| `check::plugin::<MyPlugin>()`                      | the metadata, and that `export!` names the traits it needs |
| `check::metadata(&metadata)`                       | names, `shown_as`, keys, cell sizes |
| `check::exports(&metadata, exists)`                | each way a type is shown has its exports (`plugin_api::exports` names them), typing hints have `encode` |
| `check::cells(&cells, bit_count, bits_per_cell)`   | `render`'s cells cover exactly the bits, each the right size |
| `check::measured(&lengths, bit_count, last)`       | `measure`'s lengths cover some of the chunk and stay inside it, all of it when `last` |
| `check::same_cuts(&lengths, &cells)`               | `measure` cuts the bits as `render` does |
| `check::links(&output, base_bit_addr, bit_count, last)` | `links` reads some of the chunk and stays inside it, and links only from where it read |
| `check::graph(&output, base_bit_addr, bit_count, max_lines)` | `graph`'s lines, blocks and edges |
| `check::encoded(&output)`                          | `encode`'s bits lie inside its bytes |
| `check::image_size(width, height, max_pixels)`     | an `image_size` answer's size |
| `check::image(&image, max_pixels)`                 | `image`'s size and pixel count |

Each returns `Err` with the reason when a rule is broken. Tests of the first plugin:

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

| Calls | Time | Memory | If it runs over |
|-------|------|--------|-----------------|
| All others: `metadata`, `render`, `encode`, `image_size` | 80 ms per call; 500 ms in total every 2 seconds | 64 MiB | the plugin is turned off until reloaded: its cells, and its entry under **Plugins › Installed**, show `disabled` |
| `measure`, `links` | 5 s per call | 64 MiB | only that scan fails; its data shows as bytes |
| `graph` | 5 s | 64 MiB | no graph is shown |
| `image`, `text` | 5 s | 1 GiB | the row says why nothing is shown |

Plugins have no access to files or the network.

## Logging

`plugin_api::log::{info, warn, error}!` take what `format!` takes and go to BitPrism's log (the
log button in the status bar, or `:messages`), with the plugin's name in front. `debug!` and
`trace!` are dropped. Outside WebAssembly, as in tests, all five print to stderr. Log lines never
pop up, so logging on every call is fine while debugging. The log keeps the last 1000 lines.

## Versions

Two numbers matter:

- **The release** of `plugin_api`, such as `1.0.0`: its tag in the plugin API repository is
  `v1.0.0`. A new minor release (`1.1.0`) adds helpers and never breaks your code; a new major one
  (`2.0.0`) may. Any change to the protocol, even one that only adds to it, comes in a new major
  release, so a minor one never changes your plugin's `api_version`.
- **The protocol version**, `API_VERSION`: what passes between BitPrism and a plugin. Your plugin's
  `api_version` is the one of the release it was built with. BitPrism loads plugins of its own
  version (1) and of older ones it still speaks; a newer plugin needs a newer BitPrism. It only
  changes when the protocol does, not with every release.

Pin a release in `Cargo.toml`:

```toml
plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api", tag = "v1.2.0", features = ["plugin"] }
```

A tag never moves, so `cargo update` never changes your plugin's `api_version` behind your back. To
move to a newer release, change the tag, then fix what the compiler and your tests point out. A
protocol version that only adds optional fields keeps old plugins working; rebuild to use what it
adds.

| Release | `api_version` | Changes |
|---------|---------------|---------|
| 1.0.0 | 1 | first release |
| 1.1.0 | 1 | `check::Exported` documented; `check::exports` refuses `input_format` or `input_pattern` without `encode` |
| 1.2.0 | 1 | `check::measured` and `check::links` refuse a chunk read to nothing; `Broken::ImageSize` for `image_size` answers |

## Plugins that come with BitPrism

BitPrism comes with the plugins listed in `plugins/shipped.txt` (`asm` and `images`), in a
`plugins` folder beside it. Each is loaded once, on the first start that finds it. From then on it
is a normal plugin: uninstalling it removes it for good.

A BitPrism built from its own repository loads every plugin in its `plugins/` folder this way
instead, once built: `bash tools/plugins.sh` builds them all (set `WASI_SDK_PATH` for `asm`).

## License

The `plugin_api` crate and the example plugins are licensed under either the MIT license or the
Apache License 2.0, at your choice. Your own plugin can use any license.
