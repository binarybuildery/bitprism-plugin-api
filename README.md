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
`plugin_api` crate and four example plugins. Each is complete and has tests:

| Example | What it shows | Teaches |
|---------|---------------|---------|
| [`ip_address`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/ip_address) | IPv4 addresses | cells of a fixed size, typing values |
| [`bit_runs`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/bit_runs) | runs of equal bits | cells of any size, colors |
| [`netpbm`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/netpbm) | PBM, PGM and PPM pictures | images (try it on `samples/gradient.ppm`) |
| [`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) | the output of a small Linux x86-64 program it runs | lines of text |

The plugins that come with BitPrism use the same API: `asm` (a disassembler) for scans and graphs,
and `images` (BMP, PNG, JPEG and more) for images.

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
   plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api" }

   [target.'cfg(target_arch = "wasm32")'.dependencies]
   extism-pdk = "1"
   plugin_api = { git = "https://github.com/binarybuildery/bitprism-plugin-api", features = ["extism"] }
   ```

   `extism-pdk` and the `extism` feature are only needed in the `.wasm` build. Leaving them out of
   the normal build lets `cargo test` run on your machine.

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

`Cargo.lock` remembers which version of `plugin_api` you built against. `cargo update -p plugin_api`
moves to the newest.

## A first plugin

This plugin shows 24-bit numbers, as little-endian (`LE`) or big-endian (`BE`), and lets the user
type new ones. The logic lives in plain functions, so `cargo test` can test them. A small module,
built only for WebAssembly, makes them the plugin's exports.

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

Two rules for the exports:

- `metadata` returns `Json`. BitPrism reads it as JSON first, to check `api_version` and to catch
  misspelled fields.
- Every other export takes and returns `plugin_api::NamedMsgpack`. It stores field names, so a newer
  BitPrism can add fields without breaking your plugin. Do not use `extism_pdk::Msgpack`: it stores
  fields by position and breaks as soon as one is added.

## Exports

These are the functions a plugin can export. Only `metadata` is always needed.

| Export       | Gets             | Returns        | Needed for              |
|--------------|------------------|----------------|-------------------------|
| `metadata`   | nothing          | `Metadata`     | every plugin            |
| `render`     | `RenderInput`    | `Vec<Cell>`    | [cells](#cells)         |
| `encode`     | `EncodeInput`    | `EncodeOutput` | [typing values](#typing-values) (optional) |
| `measure`    | `ScanInput`      | `Vec<u64>`     | [scans](#scans) (optional) |
| `links`      | `ScanInput`      | `LinksOutput`  | [scans](#scans) (optional) |
| `graph`      | `GraphInput`     | `GraphOutput`  | [graphs](#graphs)       |
| `image_size` | `ImageSizeInput` | `ImageSize`    | [images](#images)       |
| `image`      | `ImageInput`     | `ImageOutput`  | [images](#images)       |
| `text`       | `TextInput`      | `TextOutput`   | [lines of text](#text)  |

Everything an export returns must depend only on its input. BitPrism keeps the result until those
bits change or the plugin is reloaded.

## Metadata

`metadata` describes the plugin. A field BitPrism does not know is an error, so a typo shows up when
the plugin loads.

| Field           | Meaning |
|-----------------|---------|
| `api_version`   | Always `API_VERSION`. See [Versions](#versions). |
| `name`          | Shown in the menus. No two loaded plugins may share it. Keep it the same across versions, so data typed with it keeps working. |
| `version`       | Shown when a newer copy of the plugin is about to replace this one. |
| `bits_per_cell` | Size of each cell in bits, at most 65536. `0` means cells of any size: one cell per row. |
| `sample_text`   | The widest text a cell can show. BitPrism measures it to size the cells. Optional. |
| `full_width`    | Each cell takes a whole row. |
| `key`           | A default key for the type, pressed after the conversion prefix (`c x` in Vim, `ctrl+t x` in Standard). One printable ASCII character. Optional; only for plugins without variants. |
| `alignment`     | `left`, `center` (default) or `right`. |
| `variants`      | Several types from one plugin. Optional; see [Variants](#variants). |
| `input_format`  | What a typed value looks like, such as `a.b.c.d`. Optional; see [Typing values](#typing-values). |
| `input_pattern` | A regex a typed value must match. Optional; see [Typing values](#typing-values). |

Changing `bits_per_cell` in a new version breaks data already typed with the old size: it shows an
error until retyped. If the size must change, give the plugin a new name.

## Variants

With `variants`, one plugin adds several types, named `plugin variant` (such as `U24 LE` and
`U24 BE`). They sit in the type menus under a submenu with the plugin's name. Every call says which
variant it is for in its input's `variant` field; it is `None` for a plugin without variants. Data
keeps its variant across plugin versions as long as the variant's name stays the same.

| Variant field   | Meaning |
|-----------------|---------|
| `name`          | No two variants of the plugin may share it. |
| `group`         | A submenu for the variant inside the plugin's submenu, such as `x86`. Optional. |
| `bits_per_cell` | This variant's cell size, if it differs from the plugin's. Optional. |
| `key`           | Like the plugin's `key`, for this variant. Optional. |
| `shown_as`      | `cells` (default), [`graph`](#graphs), [`image`](#images) or [`text`](#text). |

All variants share the plugin's `sample_text` and `alignment`.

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

`EncodeOutput::bytes` is packed the same way.

## Cells

`render` turns bits into cells.

**Cells of a fixed size** (`bits_per_cell` above 0): `render` gets one row of cells at a time. Every
cell is whole, except the last one at the end of the typed data may be shorter. Return exactly one
`Cell` per cell, each with that cell's `bit_len`. For a short cell, show what you can (the example
shows `?`).

**Cells of any size** (`bits_per_cell: 0`): `render` gets a stretch of bits and returns cells whose
`bit_len`s add up to exactly that many bits. BitPrism may later start at any cell, so each cell must
read the same on its own as after the cells before it.

If the cells do not fit these rules, or `render` returns an error, the row shows a warning sign and
the error goes to the log once.

**Colors**: `Cell::colored` colors a cell's text from the theme, so it stays readable in light and
dark mode: `Muted`, `Info`, `Success`, `Caution`, `Critical`, `Keyword` (like an instruction name),
or `Series(n)`, one of 16 different colors for telling values apart.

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
order. Unless `last` is set, stop before a cell that might run past the chunk; the next chunk starts
where you stopped. BitPrism uses it to lay out large data without rendering all of it. The lengths
must match `render` exactly. Without `measure`, BitPrism renders to find them.

**`links`** finds where cells point, such as a jump to its target. Return each
`Link { source, target }` as bit positions in the file, with `source` inside the chunk, and
`consumed_bits`: how far you read. The next chunk starts there. Links show in the Pointer column and
work with Follow Pointer. Targets outside the file are dropped.

## Graphs

A variant with `shown_as: graph` is drawn as a control-flow graph: boxes of lines joined by arrows,
which the user can pan, zoom and drag. The plugin must export `graph`. It runs in the background,
like a scan. The Data Types preview also calls it for a short selection, to show how many boxes and
arrows it has.

`graph` gets a `GraphInput`: the first bits of the typed data, at most 64 KiB, and `max_lines`
(4096). Return a `GraphOutput` with:

- `blocks`: the boxes, in address order. Each holds `lines`, and is only entered at its first line.
  A `Line` has `bit_addr` (the file position of its first bit), its `text`, and an optional `detail`
  column, like a mnemonic and its operands.
- `edges`: the arrows between blocks, by their index in `blocks`. `Taken` and `NotTaken` are the two
  ways out of a conditional branch, `Jump` an unconditional one, `Fallthrough` running on into the
  next block.
- `end_bit_addr`: just past the last line.

Lines must lie inside the bits given and be in order, every block needs at least one line, and there
may be at most `max_lines` lines and 4 edges per line. Otherwise the graph is refused and none is
shown. Edges to a block that does not exist are left out. A graph that stops before the end of the
data is shown cut off.

## Images

A variant with `shown_as: image` is drawn as a picture across the data column, scaled to fit its
width. The plugin must export `image_size` and `image`. The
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
256 MiB), `max_width` (4096) and `max_pixels` (32 Mi). Return `ImageOutput::Image` with:

- `width` and `height`
- `pixels`: row by row from the top left, no gaps between rows
- `format`: `rgba8`, `rgb8` or `gray8`
- `filter`: `smooth` (default) blends pixels when scaling; `pixelated` keeps each a sharp square,
  for pixel art and charts

Or return `Invalid { reason }` when there is no picture. An image wider than `max_width` may be
scaled down. One with more than `max_pixels` pixels, or with the wrong number of pixels for its
size, is refused.

An image can show anything, not only picture files: a plugin can draw a chart of the values it reads.

## Text

A variant with `shown_as: text` shows lines of text the plugin writes about the data, such as what a
program prints when the
[`run`](https://github.com/binarybuildery/bitprism-plugin-api/tree/main/examples/run) example runs
it. The plugin must export `text`. Each line takes one row, in the editor's font, and is cut off at
the edge of the data column, so wrap long lines yourself. BitPrism only asks for text it is showing;
until it arrives, the data takes one row.

`text` runs in the background. It gets a `TextInput`: all of the data (at most 256 MiB),
`max_lines` (100 000) and `max_line_chars` (1024). Return `TextOutput::Lines`: each `TextLine` is a
list of `TextSpan`s, each with `text` and an optional `color` (the same colors as cells). Lines and
characters past the maximums are left out. A tab moves to the next multiple of eight columns; other
control characters are dropped. Return `Invalid { reason }` when there is nothing to write; the row
shows the reason. The Data Types preview does not run `text`.

## Typing values

With `encode` exported, editing or inserting on a cell of this type opens a text prompt. The text
goes to `encode`, and the bits it returns are written. When replacing a cell, they must be exactly
as many bits as the cell, and the prompt starts with the cell's current text. Return an error to
reject the text; the message shows under the prompt. Without `encode`, the type is read-only.

Two optional metadata fields help the user type:

- `input_format` is shown under the prompt, and as its placeholder text when replacing.
- `input_pattern` is a [`regex`](https://docs.rs/regex) the whole text must match. A key that makes a
  match impossible is refused (deleting always works), and the prompt only accepts a full match. A
  broken pattern stops the plugin from loading.

`encode` must still check the value itself: the pattern cannot tell that `999.1.1.1` is out of range.

## Limits

| Calls | Time | Memory | If it runs over |
|-------|------|--------|-----------------|
| All others: `metadata`, `render`, `encode`, `image_size` | 80 ms per call; 500 ms in total every 2 seconds | 64 MiB | the plugin is turned off until reloaded: its cells, and its entry under **Plugins › Installed**, show `disabled` |
| `measure`, `links` | 5 s per call | 64 MiB | only that scan fails; its data shows as bytes |
| `graph` | 5 s | 64 MiB | no graph is shown |
| `image`, `text` | 5 s | 1 GiB | the row says why nothing is shown |

Plugins have no access to files or the network.

## Logging

`extism_pdk`'s `info!`, `warn!` and `error!` go to BitPrism's log (the log button in the status bar,
or `:messages`), with the plugin's name in front. `debug!` and `trace!` are dropped. Log lines never
pop up, so logging on every call is fine while debugging. The log keeps the last 1000 lines.

## Versions

`api_version` is the `API_VERSION` of the `plugin_api` your plugin was built with. BitPrism loads
plugins of its own version (8) and older ones back to 7. A newer plugin needs a newer BitPrism.

A new version that only adds optional fields keeps old plugins working; rebuild to use what it adds.
Plugins built before version 7 must be rebuilt.

| Version | Changes |
|---------|---------|
| 8 | text variants and the `text` export |
| 7 | `shown_as: graph` replaces `graph: true`; image variants with `image_size` and `image` |

## Plugins that come with BitPrism

BitPrism comes with the plugins listed in `plugins/shipped.txt` (`asm` and `images`), in a
`plugins` folder beside it. Each is loaded once, on the first start that finds it. From then on it
is a normal plugin: uninstalling it removes it for good.

A BitPrism built from its own repository loads every plugin in its `plugins/` folder this way
instead, once built: `bash tools/plugins.sh` builds them all (set `WASI_SDK_PATH` for `asm`).

## License

The `plugin_api` crate and the example plugins are licensed under either the MIT license or the
Apache License 2.0, at your choice. Your own plugin can use any license.
