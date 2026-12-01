//! Messages exchanged between BitPrism and its wasm plugins, the traits a plugin implements, and
//! the checks BitPrism runs on what it answers. The plugin guide (the repository's README) lists
//! the exports and their rules.
//!
//! Bits are packed least significant first: bit `i` is bit `i % 8` of byte `i / 8`.

pub use bits::Bits;
pub use cells::{Cell, Color, EncodeInput, EncodeOutput, RenderInput};
pub use graph::{Block, Edge, EdgeKind, GraphInput, GraphOutput, Line};
pub use image::{Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, PixelFormat};
pub use metadata::{Alignment, Cells, Metadata, ShownAs, Variant};
pub use plugin::{Encode, Graph, Images, Links, Measure, Plugin, Render, Text};
pub use scan::{Link, LinksOutput, ScanInput};
pub use text::{TextInput, TextLine, TextOutput, TextSpan};
#[cfg(feature = "extism")]
pub use wire::NamedMsgpack;

mod bits;
mod cells;
pub mod check;
#[doc(hidden)]
pub mod export;
mod graph;
mod image;
#[cfg(feature = "plugin")]
pub mod log;
mod metadata;
mod plugin;
mod scan;
mod text;
#[cfg(feature = "extism")]
mod wire;

/// The protocol version this crate describes. BitPrism loads plugins built against it or any
/// older version it still speaks, and refuses newer ones.
pub const API_VERSION: u32 = 1;
