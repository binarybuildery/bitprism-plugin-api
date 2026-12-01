//! Messages exchanged between the hex editor and its wasm plugins.
//!
//! A plugin exports `metadata() -> Metadata`, `render(RenderInput) -> Vec<Cell>`, and optionally
//! `encode(EncodeInput) -> EncodeOutput`, `measure(ScanInput) -> Vec<u64>`,
//! `links(ScanInput) -> LinksOutput`, `graph(GraphInput) -> GraphOutput`,
//! `image_size(ImageSizeInput) -> ImageSize`, `image(ImageInput) -> ImageOutput` and
//! `text(TextInput) -> TextOutput`. [`Metadata`]
//! is JSON, so the host can check `api_version` and field names whatever else changed; the rest
//! is msgpack with field names (`NamedMsgpack`, behind the `extism` feature), so payloads can grow
//! without breaking older plugins.
//!
//! Bits are packed least significant first: bit `i` is bit `i % 8` of byte `i / 8`.

use serde::{Deserialize, Serialize};

pub use image::{Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, PixelFormat};
pub use text::{TextInput, TextLine, TextOutput, TextSpan};
#[cfg(feature = "extism")]
pub use wire::NamedMsgpack;

mod image;
mod text;
#[cfg(feature = "extism")]
mod wire;

/// The protocol version this crate describes. The host accepts plugins built against it or any
/// older version it still speaks, and refuses newer ones.
pub const API_VERSION: u32 = 8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    /// [`API_VERSION`] the plugin was built against, which the host may be newer than.
    pub api_version: u32,
    /// Unique among loaded plugins; identifies the plugin across versions.
    pub name: String,
    pub version: String,
    /// Bits per cell of the plugin, and of each variant naming none; `0` means variable length,
    /// one cell per row.
    pub bits_per_cell: u64,
    /// The widest text a cell can show, from which the host sizes cells.
    #[serde(default)]
    pub sample_text: Option<String>,
    /// Each cell takes the whole row.
    #[serde(default)]
    pub full_width: bool,
    /// The key that, after the keymap's conversion prefix (`c` in the vim keymap), converts the
    /// selection to this type, unless the user binds it otherwise. For a plugin without variants;
    /// each variant names its own.
    #[serde(default)]
    pub key: Option<char>,
    #[serde(default)]
    pub alignment: Alignment,
    /// Named flavours of the type, each its own entry in the type menus. The one picked arrives
    /// as `variant` in every input.
    #[serde(default)]
    pub variants: Vec<Variant>,
    /// How a typed value looks, e.g. `a.b.c.d`; shown when entering one for `encode`.
    #[serde(default)]
    pub input_format: Option<String>,
    /// A regex a typed value must match in full; keystrokes that can't lead to a match are
    /// refused. `encode` still gets the final say.
    #[serde(default)]
    pub input_pattern: Option<String>,
}

/// One flavour of a plugin's type, e.g. `LE` or `x86 64-bit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub name: String,
    /// The submenu the type menus file it under, e.g. `ARM`; `None` lists it directly.
    #[serde(default)]
    pub group: Option<String>,
    /// Its bits per cell, when they differ from [`Metadata::bits_per_cell`].
    #[serde(default)]
    pub bits_per_cell: Option<u64>,
    /// As [`Metadata::key`], for this variant.
    #[serde(default)]
    pub key: Option<char>,
    #[serde(default)]
    pub shown_as: ShownAs,
}

/// How a variant's leaves are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShownAs {
    /// As the cells `render` cuts them into.
    #[default]
    Cells,
    /// As the control-flow graph `graph` builds, the whole leaf one drawing.
    Graph,
    /// As the image `image` draws, the whole leaf one picture across the data column.
    Image,
    /// As the lines `text` writes, the whole leaf one run of rows. Since v8.
    Text,
}

impl Variant {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            group: None,
            bits_per_cell: None,
            key: None,
            shown_as: ShownAs::Cells,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    Left,
    #[default]
    Center,
    Right,
}

/// Bits to render, starting at `base_bit_addr` in the file.
///
/// Fixed-size plugins get whole cells but for a possibly shorter last one, and answer with one
/// [`Cell`] each; variable-size plugins get one row's cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// One rendered cell; the cells of a [`RenderInput`] must cover exactly its `bit_count` bits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub bit_len: u64,
    pub text: String,
    /// Tints the text; `None` keeps the default text color.
    pub color: Option<CellColor>,
    /// A second column after the text, left-aligned at a fixed offset, in the default text
    /// color: an instruction's operands after its mnemonic.
    #[serde(default)]
    pub detail: Option<String>,
}

impl Cell {
    #[must_use]
    pub fn new(bit_len: u64, text: impl Into<String>) -> Self {
        Self {
            bit_len,
            text: text.into(),
            color: None,
            detail: None,
        }
    }

    #[must_use]
    pub const fn colored(mut self, color: CellColor) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// A text color from the current theme, so cells stay readable in light and dark mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellColor {
    Muted,
    Info,
    Success,
    Caution,
    Critical,
    /// The color of a language's keywords, such as an instruction's mnemonic.
    Keyword,
    /// One of 16 distinct hues, wrapping past the last, for telling values apart.
    Series(u8),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodeInput {
    pub text: String,
    /// One of [`Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// The bits to write for an [`EncodeInput`]: the first `bit_count` bits of `bytes`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodeOutput {
    #[serde(with = "serde_bytes")]
    pub bytes: Vec<u8>,
    pub bit_count: u64,
}

/// One chunk of a variable-size type's bits, starting at `base_bit_addr` in the file, for
/// `measure` and `links`. A long range comes chunk by chunk, each starting where the one before
/// stopped.
///
/// `measure` answers with the bit length of each cell, in order, exactly as `render` would cut
/// them. Unless `last`, it may stop before a cell that could run past the chunk; the next chunk
/// then starts there. With `last`, the cells cover all `bit_count` bits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// No more bits follow this chunk.
    pub last: bool,
    /// One of [`Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// What `links` found in a [`ScanInput`]: the places its cells point to, and how many of its
/// bits it read. Unless `last`, it may stop before a cell that could run past the chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinksOutput {
    pub links: Vec<Link>,
    pub consumed_bits: u64,
}

/// A cell that points elsewhere in the file, such as a jump to its target. Both are absolute bit
/// addresses: `source` where the cell starts, `target` where it points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub source: u64,
    pub target: u64,
}

/// The bits of a graph variant's leaf, starting at `base_bit_addr` in the file, for `graph`: no
/// more than the host draws.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`Metadata::variants`].
    pub variant: Option<String>,
    /// Lines past this many are left out; the graph then ends where they start.
    pub max_lines: u64,
}

/// The control-flow graph of a [`GraphInput`]: blocks of lines, and the edges between them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphOutput {
    pub blocks: Vec<Block>,
    pub edges: Vec<Edge>,
    /// The absolute bit address one past the last line: short of the input's end when lines were
    /// left out.
    pub end_bit_addr: u64,
}

/// A straight run of lines, entered only at its first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub lines: Vec<Line>,
}

/// One line of a block, such as an instruction: its text, then a second column, such as the
/// operands after a mnemonic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// Absolute bit address of its first bit.
    pub bit_addr: u64,
    pub text: String,
    #[serde(default)]
    pub detail: String,
}

/// Control passing from the end of block `from` to the start of block `to`, indices into
/// [`GraphOutput::blocks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub from: u32,
    pub to: u32,
    pub kind: EdgeKind,
}

/// Why control passes along an [`Edge`], which is what its color says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// A conditional branch, taken.
    Taken,
    /// A conditional branch, not taken.
    NotTaken,
    /// An unconditional branch.
    Jump,
    /// Running on into the next block.
    Fallthrough,
}

#[cfg(test)]
mod tests;
