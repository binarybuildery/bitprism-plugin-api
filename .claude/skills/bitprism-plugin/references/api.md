# plugin_api at a glance

Condensed from the plugin API's README. When this and the README of your pinned release disagree,
the README wins.

## Contents
- Metadata and variants
- Inputs and `Bits`
- Colors
- Cells (`Render`, `Encode`, `Measure`, `Links`)
- Images (`Images`)
- Text (`Text`)
- Graphs (`Graph`)
- `check` functions
- Limits

## Metadata and variants

```rust
pub struct MyType;
plugin_api::export!(MyType: Render, Encode);   // name exactly the traits you implement

impl Plugin for MyType {
    fn metadata() -> Metadata {
        Metadata::new("Name", env!("CARGO_PKG_VERSION"), ShownAs::Cells(Cells::fixed(32)))
            .key('x')                      // default key after the conversion prefix, optional
            .input_format("a.b.c.d")       // shown under the edit prompt; needs Encode
            .input_pattern("[0-9.]{1,15}") // regex the whole typed text must match; needs Encode
    }
}
```

- `ShownAs::Cells(Cells)`, `ShownAs::Image`, `ShownAs::Text`, `ShownAs::Graph`.
- `Cells::fixed(bits)` (at most 65536) or `Cells::any_size()`, then `.sample_text("widest")`,
  `.full_width()` and `.alignment(Alignment::Left | Center | Right)`.

### Variants

Several types from one plugin, shown in the menus as a submenu with the plugin's name:

```rust
fn metadata() -> Metadata {
    let cells = || ShownAs::Cells(Cells::fixed(32));
    Metadata::with_variants(
        "Timestamp",
        env!("CARGO_PKG_VERSION"),
        [Variant::new("LE", cells()), Variant::new("BE", cells()).group("big-endian").key('t')],
    )
    .input_format("YYYY-MM-DD hh:mm:ss")   // typing hints apply to every variant
}

fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
    let big_endian = input.variant.as_deref() == Some("BE");   // None for a plugin without variants
    ...
}
```

- `Variant::new(name, ShownAs)`: variants may be shown differently (cells and a graph, say).
- Every input carries `variant: Option<String>`, `EncodeInput` too (`EncodeInput::new(text).variant("BE")`
  in tests).
- With variants, the plugin itself has no `shown_as` and no `key`.

## Inputs and `Bits`

Every input carries `bits` (packed lowest first), `bit_count` and `base_bit_addr` (where it starts
in the file), and implements `Bits`:

| Method | Gives |
|---|---|
| `len()`, `is_empty()` | `bit_count` |
| `start()` | `base_bit_addr` |
| `bit(i)` | bit `i`, `None` past the end |
| `read_bits(start, count)` | up to 64 bits as a number, the first bit lowest; `None` if they run past the end |
| `whole_bytes()` | the bytes all of whose bits are the input's, borrowed (no copy); for an input that doesn't start on a byte, they start at its first bit, not at a file byte |
| `byte_aligned()` | the input starts on a byte boundary of the file |

Tests build inputs with `new(bytes, bit_count)` and setters. Every input has `.at(base_bit_addr)`
and `.variant(name)`; then `ScanInput`/`ImageSizeInput` `.last(bool)`, `ImageInput`
`.max_width(n)`/`.max_pixels(n)`, `TextInput` `.max_lines(n)`/`.max_line_chars(n)`, `GraphInput`
`.max_lines(n)`. They start unlimited. Struct literals don't compile (`#[non_exhaustive]`), but every
input and answer derives `Clone`, `Debug` and `PartialEq`, so tests can compare whole cells and
images.

## Colors

`Color` (`Copy`, `PartialEq`) names a role, and the theme picks the hue, so it stays readable in
light and dark mode. Roughly: `Critical` red, `Caution` amber, `Success` green, `Info` blue,
`Keyword` like an instruction name, `Muted` dimmed, and `Series(0..16)` sixteen distinct hues for
telling values apart (it wraps past 15). Cells, text spans and their lines take colors; images use
their own pixels.

## Cells

- `render(RenderInput) -> Vec<Cell>`. `Cell::new(bit_len, text)`, `.colored(Color::…)`,
  `.with_detail(text)`; fields `bit_len`, `text`, `color: Option<Color>`, `detail: Option<String>`.
  The detail is drawn at a fixed 100 px into the cell.
  - Fixed size: one cell per cell, each `bits_per_cell` long, but for a shorter last one.
  - Any size: cells whose lengths add up to exactly `bit_count`, each reading the same alone as
    after the cells before it.
- `encode(EncodeInput { text, variant }) -> EncodeOutput::new(bytes, bit_count)`. An `Err` message
  shows under the prompt. Replacing needs exactly the cell's bit count.
- `measure(ScanInput) -> Vec<u64>`: the bit length of each cell, exactly as `render` cuts them.
  Without `last`, stop before a cell that might run past the chunk, but return at least one. Chunks
  are 256 KiB; data under 16 KiB is measured in one call while drawing.
- `links(ScanInput) -> LinksOutput::new(vec![Link::new(source_bit, target_bit)], consumed_bits)`:
  where cells point, as absolute bit addresses, for the Pointer column and Follow Pointer. Chunks are
  64 KiB.

## Images

- `image_size(ImageSizeInput) -> ImageSize`: `Known { width, height }`, `NeedMore { bit_count }`
  (up to 1 MiB in all) or `Invalid { reason }`. Gets the first 64 KiB, `last` when that is all.
- `image(ImageInput) -> ImageOutput`: `Image(Image::new(w, h, PixelFormat::{Rgba8, Rgb8, Gray8},
  pixels).filter(Filter::{Smooth, Pixelated}))` or `Invalid { reason }`. Pixels row by row from the
  top left, no padding. `max_width` (4096; wider is scaled down) and `max_pixels` (32 Mi; more is
  refused).

## Text

`text(TextInput) -> TextOutput`: `Lines(vec![TextLine::new("text")])` or
`TextLine::from_spans(vec![TextSpan::new("a").colored(Color::Muted), ...])`, or
`Invalid { reason }`. Fields: `TextLine.spans`, `TextSpan.text`, `TextSpan.color`. There is no
`check` for text; its rules:
- `max_lines` (100 000) and `max_line_chars` (1024): the rest is dropped, so don't build it.
- Each line is one row in the editor's font, cut off at the edge of the data column, whose width
  depends on the window. Wrap or shorten long lines yourself; 100 to 120 characters is a sensible
  width.
- A tab moves to the next multiple of 8 columns; other control characters are dropped. Escape them
  if they matter.

## Graphs

`graph(GraphInput) -> GraphOutput::new(blocks, edges, end_bit_addr)`. Gets the first 64 KiB and
`max_lines` (4096).
- `Block::new(lines)`, entered only at its first line; blocks in address order.
- `Line::new(bit_addr, text).with_detail(operands)`: each line at a bit of its own, inside the input.
- `Edge::new(from_block, to_block, EdgeKind::{Taken, NotTaken, Jump, Fallthrough})`, at most 4 per
  line. Edges to blocks that don't exist are dropped quietly.

## `check` functions

| Check | For |
|---|---|
| `check::plugin::<P>()` | the metadata, and that `export!` names the traits it needs |
| `check::metadata(&m)`, `check::exports(&m, exists)` | names, keys, cell sizes; exports per way shown |
| `check::cells(&cells, bit_count, bits_per_cell)` | `render` covers exactly the bits (`0` for any size) |
| `check::measured(&lengths, bit_count, last)` | `measure` stays inside the chunk, covers it all when `last` |
| `check::same_cuts(&lengths, &cells)` | `measure` cuts as `render` does |
| `check::links(&out, base, bit_count, last)` | `links` reads some of the chunk and stays in it |
| `check::graph(&out, base, bit_count, max_lines)` | lines, blocks and edges |
| `check::encoded(&out)` | `encode`'s bits lie inside its bytes |
| `check::image_size(w, h, max_pixels)`, `check::image(&image, max_pixels)` | sizes and pixel counts |

## Limits

| Calls | Time | Memory | Over it |
|---|---|---|---|
| `metadata`, `render`, `encode`, `image_size` | 80 ms a call, 500 ms per 2 s | 64 MiB | plugin disabled until reloaded |
| `measure`, `links` | 5 s | 64 MiB | that scan fails |
| `graph` | 5 s | 64 MiB | no graph |
| `image`, `text` (up to 256 MiB of data) | 5 s | 1 GiB | the row says why |

`log::{info, warn, error}!` write to BitPrism's log (`debug!`/`trace!` are dropped); in tests they
print to stderr.
