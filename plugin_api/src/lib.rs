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
pub use plugin::{Encode, Error, Graph, Images, Links, Measure, Plugin, Render, Text};
pub use scan::{Link, LinksOutput, ScanInput};
pub use text::{TextInput, TextLine, TextOutput, TextSpan};
#[cfg(feature = "extism")]
pub use wire::NamedMsgpack;

/// `new` and the setters of an input carrying bits: at the start of the file and for no variant
/// unless set, without a limit unless one is set.
macro_rules! bits_input {
    ($input:ident { $($field:ident: $type:ty = $default:expr),* $(,)? }) => {
        impl $input {
            /// The first `bit_count` bits of `bits`.
            #[must_use]
            pub fn new(bits: impl Into<Vec<u8>>, bit_count: u64) -> Self {
                Self {
                    bits: bits.into(),
                    bit_count,
                    base_bit_addr: 0,
                    variant: None,
                    $($field: $default),*
                }
            }

            /// Starting at `base_bit_addr` in the file.
            #[must_use]
            pub const fn at(mut self, base_bit_addr: u64) -> Self {
                self.base_bit_addr = base_bit_addr;
                self
            }

            /// For `variant`, one of [`crate::Metadata::variants`].
            #[must_use]
            pub fn variant(mut self, variant: impl Into<String>) -> Self {
                self.variant = Some(variant.into());
                self
            }

            $(
                #[must_use]
                pub const fn $field(mut self, $field: $type) -> Self {
                    self.$field = $field;
                    self
                }
            )*
        }
    };
}

mod bits;
mod cells;
pub mod check;
pub mod exports;
mod graph;
mod image;
#[cfg(feature = "plugin")]
pub mod log;
#[doc(hidden)]
pub mod macro_support;
mod metadata;
mod plugin;
mod scan;
mod text;
#[cfg(feature = "extism")]
mod wire;

/// The protocol version this crate speaks, raised only when what crosses between BitPrism and a
/// plugin changes, not with each release of the crate. BitPrism loads plugins built against it or
/// any older version it still speaks, and refuses newer ones.
pub const API_VERSION: u32 = 1;
