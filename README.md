# Writing a plugin

A plugin is a WebAssembly module that adds a data type: it turns bits into cell text, and optionally
text back into bits, or draws them as a graph, an image or lines of text. Plugins run sandboxed through
[Extism](https://extism.org), so they can be written in any language with an Extism PDK. This guide
uses Rust.

The [plugin API repository](https://github.com/binarybuildery/bitprism-plugin-api) holds the
`plugin_api` crate and example plugins:

- [`ip_address`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/ip_address):
  fixed-size, byte data. A complete example.
- [`bit_runs`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_runs):
  variable-length, bit data, colors. A complete example.
- [`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run): a small x86-64
  interpreter that runs a static Linux "hello world" and shows its output as a terminal. Shows text
  variants.
- [`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm):
  PBM, PGM and PPM pictures, one variant each. Shows images; `samples/gradient.ppm` tries it.

The plugins shipped with BitPrism use the same API: `asm` (a disassembler) for the scan exports and
control-flow graphs, and `images` (BMP, PNG, JPEG and more) for images.

## Setup

```sh
rustup target add wasm32-wasip1
cargo new --lib my_plugin
```

`Cargo.toml`:

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2024"

[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
extism-pdk = "1"
plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api", features = ["extism"] }
```

`Cargo.lock` pins the commit of `plugin_api` you built against; `cargo update -p plugin_api` moves to
the latest one.

`plugin_api` holds the message types and `API_VERSION`; its `extism` feature adds `NamedMsgpack`,
the encoding the exports use. Both `extism-pdk` and that feature are only needed in the wasm build;
leaving them out of the native one is what lets `cargo test` run.

## The exports

| Export       | Input            | Output         | Encoding      | Required             |
|--------------|------------------|----------------|---------------|----------------------|
| `metadata`   | none             | `Metadata`     | JSON          | yes                  |
| `render`     | `RenderInput`    | `Vec<Cell>`    | named msgpack | for types with cells |
| `encode`     | `EncodeInput`    | `EncodeOutput` | named msgpack | no                   |
| `measure`    | `ScanInput`      | `Vec<u64>`     | named msgpack | no                   |
| `links`      | `ScanInput`      | `LinksOutput`  | named msgpack | no                   |
| `graph`      | `GraphInput`     | `GraphOutput`  | named msgpack | for graph variants   |
| `image_size` | `ImageSizeInput` | `ImageSize`    | named msgpack | for image variants   |
| `image`      | `ImageInput`     | `ImageOutput`  | named msgpack | for image variants   |
| `text`       | `TextInput`      | `TextOutput`   | named msgpack | for text variants    |

Keep the logic in plain functions and the exports in a wasm-only module that wraps them:

```rust
use plugin_api::{API_VERSION, Alignment, Cell, EncodeOutput, Metadata, Variant};

const CELL_BITS: u64 = 24;

fn plugin_metadata() -> Metadata {
    Metadata {
        api_version: API_VERSION,
        name: "U24".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        bits_per_cell: CELL_BITS,
        sample_text: Some("16777215".into()),
        full_width: false,
        key: None,
        alignment: Alignment::Right,
        variants: vec![Variant::new("LE"), Variant::new("BE")],
        input_format: Some("0 to 16777215".into()),
        input_pattern: Some("[0-9]{1,8}".into()),
    }
}

fn big_endian(variant: Option<&str>) -> bool {
    variant == Some("BE")
}

fn render_cells(bytes: &[u8], bit_count: u64, big_endian: bool) -> Vec<Cell> {
    (0..bit_count.div_ceil(CELL_BITS))
        .map(|index| {
            let start = index * CELL_BITS;
            let bit_len = (bit_count - start).min(CELL_BITS);
            let byte = (start / 8) as usize;
            let text = match bytes.get(byte..byte + 3) {
                Some(&[a, b, c]) if bit_len == CELL_BITS => {
                    let [lo, mid, hi] = if big_endian { [c, b, a] } else { [a, b, c] };
                    u32::from_le_bytes([lo, mid, hi, 0]).to_string()
                }
                _ => "?".into(),
            };
            Cell::new(bit_len, text)
        })
        .collect()
}

fn encode_text(text: &str, big_endian: bool) -> Result<EncodeOutput, String> {
    let value: u32 = text.trim().parse().map_err(|_| format!("not a number: {text:?}"))?;
    if value >= 1 << 24 {
        return Err(format!("{value} does not fit in 24 bits"));
    }
    let [lo, mid, hi, _] = value.to_le_bytes();
    let bytes = if big_endian { vec![hi, mid, lo] } else { vec![lo, mid, hi] };
    Ok(EncodeOutput { bytes, bit_count: CELL_BITS })
}

#[cfg(target_arch = "wasm32")]
mod exports {
    use extism_pdk::{Error, FnResult, Json, WithReturnCode, plugin_fn};
    use plugin_api::{Cell, EncodeInput, EncodeOutput, Metadata, NamedMsgpack, RenderInput};

    #[plugin_fn]
    pub fn metadata(_: ()) -> FnResult<Json<Metadata>> {
        Ok(Json(super::plugin_metadata()))
    }

    #[plugin_fn]
    pub fn render(
        NamedMsgpack(input): NamedMsgpack<RenderInput>,
    ) -> FnResult<NamedMsgpack<Vec<Cell>>> {
        let big_endian = super::big_endian(input.variant.as_deref());
        Ok(NamedMsgpack(super::render_cells(&input.bits, input.bit_count, big_endian)))
    }

    #[plugin_fn]
    pub fn encode(
        NamedMsgpack(input): NamedMsgpack<EncodeInput>,
    ) -> FnResult<NamedMsgpack<EncodeOutput>> {
        super::encode_text(&input.text, super::big_endian(input.variant.as_deref()))
            .map(NamedMsgpack)
            .map_err(|e| WithReturnCode::new(Error::msg(e), 1))
    }
}
```

Use `Json` for `metadata` and `plugin_api::NamedMsgpack` for the others, as above: the editor reads
metadata as JSON so it can check `api_version` and reject misspelled fields. `NamedMsgpack` writes
field names, so a newer editor can add fields without breaking the plugin. Not `extism_pdk::Msgpack`:
it is positional, and its payloads break as soon as a field is added.

## Metadata

| Field           | Meaning                                                                                  |
|-----------------|------------------------------------------------------------------------------------------|
| `api_version`   | Always `API_VERSION`. See Versions.                                                      |
| `name`          | Shown in menus; unique among loaded plugins. Cells typed with it keep working across versions. |
| `version`       | Shown when a plugin of the same name is about to be replaced.                             |
| `bits_per_cell` | Fixed cell size, at most 65536. `0` makes the plugin variable-length: one cell per row.   |
| `sample_text`   | The widest text a cell can show; the editor measures it to size cells. Optional.         |
| `full_width`    | Each cell takes a whole row.                                                             |
| `key`           | A printable ASCII key bound by default after the conversion prefix (`c x`, `ctrl+t x`). Optional; only without `variants`. |
| `alignment`     | `left`, `center` (default) or `right`.                                                   |
| `variants`      | Named flavours of the type. Optional; see below.                                         |
| `input_format`  | How a value typed for `encode` looks, e.g. `a.b.c.d`. Optional; see Encoding.            |
| `input_pattern` | A regex a value typed for `encode` must match in full. Optional; see Encoding.           |

Unknown fields are an error, so a typo is caught at load rather than silently defaulting.

## Variants

A plugin with `variants` registers one type per variant, shown as `name variant` (`U24 LE`,
`U24 BE`) and listed in the type menus under a submenu of the plugin's name. Every call says which
one it is for in its input's `variant` (`RenderInput::variant`, `EncodeInput::variant` and so on);
it is `None` for a plugin without variants. Cells keep their variant across plugin versions as long
as its name stays.

| Variant field   | Meaning                                                                                  |
|-----------------|------------------------------------------------------------------------------------------|
| `name`          | Unique within the plugin.                                                                |
| `group`         | A submenu the variant is filed under inside the plugin's, e.g. `x86`. Optional.          |
| `bits_per_cell` | This variant's cell size, when it differs from the plugin's. Optional.                   |
| `key`           | Like the plugin's `key`, for this variant. Optional.                                     |
| `shown_as`      | `cells` (default), `graph` (a control-flow graph `graph` builds; see Graphs), `image` (an image `image` draws; see Images) or `text` (lines `text` writes; see Text). |

The variants share the plugin's sample text and alignment.

## Keys

Every type a plugin registers is a keymap action, listed under **Settings › Keymap › Conversions**
and bindable like any other. `key` only picks its default binding: the keymap's conversion prefix,
then the key. A key the keymap or another plugin already uses is reported when the plugin loads;
the built-in binding wins, and the user can rebind either.

Changing `bits_per_cell` in a new version leaves cells already typed with the old size showing an
error until they are retyped; give the plugin a new name instead if the cell size changes.

## Bits

`RenderInput::bits` and `EncodeOutput::bytes` pack bits least significant first: bit `i` is bit
`i % 8` of byte `i / 8`. For data that starts on a byte boundary, that is simply the file's bytes.
`bit_count` says how many bits are real; the rest of the last byte is zero.
`RenderInput::base_bit_addr` is the position of the first bit in the file.

## Rendering

A fixed-size plugin is called once per row with that row's cells: whole cells, except that the last
one is shorter at the end of a typed range. Return exactly one `Cell` per cell, each with that cell's
`bit_len`; show what you can for a short one (the example shows `?`). Anything else, or an error
returned from `render`, and the row's cells show a warning sign; the full message is reported once in
the editor's log.

`Cell::colored` tints a cell's text with a theme color, so it stays readable in light and dark mode:
`Muted`, `Info`, `Success`, `Caution`, `Critical`, `Keyword` (as an instruction mnemonic), or
`Series(n)`, one of 16 distinct hues for telling values apart. `Cell::with_detail` adds a second
column after the text, as an instruction's operands after its mnemonic; it is shown in the editor's
default text color.

A variable-length plugin (`bits_per_cell: 0`) is given a run of bits and returns cells whose
`bit_len`s add up to exactly that many bits. The editor may later start decoding at any cell
boundary, so a cell must decode the same on its own as in context.

The editor keeps what `render` returned until those bits change or the plugin is reloaded, so
`render` must depend only on its input.

## Scans

Two optional exports run over long stretches of data, off the UI thread, on instances of their own:
each call may run for 5 seconds and they do not count against the drawing budget. A range under
16 KiB is measured while drawing instead, in one call held to the limits below. Both get a
`ScanInput`: a chunk of bits as in `RenderInput`, and `last`, set when the chunk ends where the
typed range ends. A chunk that is not the last may end in the middle of a cell. A scan longer than
one chunk (256 KiB for `measure`, 64 KiB for `links`) runs as the document's job: the status bar
shows its progress, edits wait for it, and the user can cancel it between chunks.

`measure` is for a variable-length plugin: return the `bit_len` of each cell `render` would make, in
order, stopping before a cell that might run past the chunk unless `last`. The editor lays out large
ranges with it instead of rendering them, and feeds the next chunk from where the lengths stopped.
The lengths must be exactly those `render` makes; without `measure`, the editor renders to measure.

`links` finds where cells point inside the document, as a branch to its target: return each
`Link { source, target }` as absolute bit positions, `source` inside the chunk, and in
`consumed_bits` how far the chunk was read. The next chunk starts there. Links are drawn in the
Pointer column and followed with Follow Pointer. Targets outside the document are dropped.

## Graphs

A variant with `shown_as: graph` is drawn as a control-flow graph: boxes of lines, wired by arrows,
which the user can pan, zoom and drag. A plugin with such a variant must export `graph`; it runs
off the UI thread like a scan, except for the Data Types preview of a short selection, which
shows the block and edge counts. It gets a `GraphInput`: the leading bits of the typed range as in
`RenderInput`, at most 64 KiB, and `max_lines` (4096). Return a `GraphOutput`:

- `blocks`, each a run of `lines` entered only at its first, in address order. A `Line` has the
  absolute `bit_addr` of its first bit, its `text` and an optional `detail` column, as an
  instruction's mnemonic and operands.
- `edges` between blocks, by index into `blocks`: `Taken` and `NotTaken` for the two arms of a
  conditional branch, `Jump` for an unconditional one, `Fallthrough` for running on into the next
  block.
- `end_bit_addr`, one past the last line. Leave out lines past `max_lines`; a graph that ends short
  of the range is shown cut off, and converting a selection to it converts only as far as it reaches.

Lines must lie inside the bits given and run in order, every block needs a line, there may be no
more than `max_lines` lines, and no more than 4 edges per line; otherwise the graph is refused and
the leaf shows none. Edges naming no block are left out.

## Images

A variant with `shown_as: image` is drawn as an image across the data column, scaled to its width
and keeping its aspect. A plugin with such a variant must export both `image_size` and `image`.
The [`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm)
example is a complete one; the `images` plugin shipped with BitPrism draws its images the same way.
The editor only asks about a leaf that is shown; a folded one waits until it is unfolded.

`image_size` sizes the leaf's rows before any pixel exists. It runs while the editor draws, held to
the limits below, and gets an `ImageSizeInput`: the leaf's first 64 KiB as in `RenderInput`, and
`last`, set when that is all of the leaf. Return `ImageSize::Known { width, height }`, or
`NeedMore { bit_count }` when the size lies further in (the editor asks again with that many bits,
up to 1 MiB), or `Invalid { reason }` when the leaf holds no image this variant draws: its row then
shows the reason. The Data Types preview shows the size of a selection's image the same way.

`image` draws the image off the UI thread, on instances of its own with 1 GiB of memory, and may run
for 5 seconds. It gets an `ImageInput`: all of the leaf's bits, at most 256 MiB, `max_width` (4096)
and `max_pixels` (32 Mi). Return `ImageOutput::Image` with `width`, `height`, `pixels` row by row
from the top left in `format` (`rgba8`, `rgb8` or `gray8`, no padding between rows) and `filter`:
`smooth` (default) blends between pixels as the image is scaled, `pixelated` keeps each a sharp
square, for pixel art and drawn charts. A wider image may be scaled down to `max_width`; one with
more than `max_pixels` pixels, or pixels that do not make up exactly its size, is refused. Return
`Invalid { reason }` for a leaf that holds no image. An image is drawn from any bytes, not only
decoded ones: a plugin can draw what it reads, such as a chart of the values in a leaf.

The editor keeps the size and image until the leaf's bits change or the plugin is reloaded, so
both must depend only on their input.

## Text

A variant with `shown_as: text` (since v8) is shown as lines of text a plugin writes of the whole
leaf, such as what a program prints when the
[`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) plugin runs it. Each
line takes a row, in the editor's font, and is cut off where the data column ends: wrap long lines
yourself. A plugin with such a variant must export `text`. The editor only asks about a leaf that is
shown; until the lines arrive, it takes one row.

`text` runs off the UI thread, on the same instances as `image` (5 seconds, 1 GiB). It gets a
`TextInput`: all of the leaf's bits, at most 256 MiB, `max_lines` (100 000) and `max_line_chars`
(1024). Return `TextOutput::Lines`, each `TextLine` a list of `TextSpan`s: `text` and an optional
`color` (a `CellColor`, as for cells; none keeps the default text color). Lines past `max_lines`
and characters past `max_line_chars` are left out; a tab moves to the next of every eight columns,
and other control characters are dropped. Return `Invalid { reason }` for a leaf that holds
nothing to write: its row shows the reason. The Data Types preview runs nothing and says the text
is written in the grid.

The editor keeps the lines until the leaf's bits change or the plugin is reloaded, so they must
depend only on the input.

## Encoding

With `encode` exported, editing or inserting on a cell of this type opens a text prompt; the text is
passed to `encode` and the returned bits written. When replacing, they must be exactly as many bits
as the cell, and the prompt starts with the cell's current text. Return an error to reject the text;
its message is shown under the prompt. Without `encode`, the type is read-only.

`input_format` is shown under the prompt, and as its placeholder when replacing. `input_pattern` is checked on
every keystroke: a key after which the text can no longer match is refused (deleting always works),
and the prompt only commits a full match. The pattern uses [`regex`](https://docs.rs/regex) syntax,
is anchored at both ends, and a malformed one fails the load. It saves the user a round trip, but
`encode` still has to validate, e.g. that `999.1.1.1` is out of range.

## Versions

`api_version` is the `API_VERSION` of the `plugin_api` the plugin was built against. The editor
loads plugins of its own version (v8) or an older one it still speaks (currently v7 and later) and
refuses newer ones, which need an editor update. Versions that only add optional fields keep an old
plugin working without a rebuild; rebuild to use what they add. Plugins built before v7 must be
rebuilt: v7 replaced the variant field `graph: true` with `shown_as: graph` and added image variants
with the `image_size` and `image` exports. v8 added text variants and the `text` export.

## Limits

Calls run while the editor draws, so each call may run for 80 ms, and all of a plugin's calls
together for 500 ms of every 2 seconds; the plugin may use 64 MiB of memory. A plugin that takes
longer is disabled until it is reloaded: its cells show `disabled`, and so does its entry under
**Plugins › Installed**. A scan call (`measure`, `links`) that runs past its 5 seconds fails
only that scan: what it should have measured shows as bytes. A `graph` call has 5 seconds too; past
them, its leaf shows no graph. An `image` or `text` call has 5 seconds and 1 GiB; past them, its leaf's
row says why it shows nothing. Plugins have no file system or network access.

## Logging

`extism_pdk`'s `info!`, `warn!` and `error!` land in the editor's log (the status bar's log button,
or `:messages`) at their level, prefixed with the plugin's name. `debug!` and `trace!` are dropped
before they leave the plugin. Log lines never pop up as toasts, so logging per call is fine while
debugging, but the log keeps only its last 1000 entries.

## Build, test, load

```sh
cargo test                                      # the plain functions, natively
cargo build --target wasm32-wasip1 --release    # target/wasm32-wasip1/release/my_plugin.wasm
```

Load the `.wasm` from **Plugins › Load Plugin…**. It is reloaded at startup, and whenever the file
changes and the editor window regains focus — rebuild, switch back, and the new version is live.
Loading a plugin whose name is already in use from another file asks before replacing it.

## Shipped plugins

BitPrism ships the plugins `asm` and `images` in a `plugins` folder beside it. Each is loaded
once, on the first start that finds it, and from then on is an ordinary plugin: uninstalling it
removes it for good.

## License

The `plugin_api` crate and the example plugins are licensed under either the MIT license or the
Apache License 2.0, at your option. Your own plugin can use any license.
