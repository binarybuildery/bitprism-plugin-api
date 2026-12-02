//! Types shown as cells ([`crate::ShownAs::Cells`]): `render` cuts bits into cells, `encode`
//! turns typed text back into bits.

use serde::{Deserialize, Serialize};

/// Bits to render, starting at `base_bit_addr` in the file.
///
/// With a fixed [`crate::Cells::bits_per_cell`], whole cells but for a possibly shorter last one,
/// answered with one [`Cell`] each. With cells of any size, a stretch of bits, answered with the
/// cells that cover exactly them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenderInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// One rendered cell; the cells of a [`RenderInput`] must cover exactly its `bit_count` bits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Cell {
    pub bit_len: u64,
    pub text: String,
    /// Tints the text; `None` keeps the default text color.
    #[serde(default)]
    pub color: Option<Color>,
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
    pub const fn colored(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// A text color from the current theme, so text stays readable in light and dark mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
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
#[non_exhaustive]
pub struct EncodeInput {
    pub text: String,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// The bits to write for an [`EncodeInput`]: the first `bit_count` bits of `bytes`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EncodeOutput {
    #[serde(with = "serde_bytes")]
    pub bytes: Vec<u8>,
    pub bit_count: u64,
}

bits_input!(RenderInput {});

impl EncodeInput {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: None,
        }
    }

    /// For `variant`, one of [`crate::Metadata::variants`].
    #[must_use]
    pub fn variant(mut self, variant: impl Into<String>) -> Self {
        self.variant = Some(variant.into());
        self
    }
}

impl EncodeOutput {
    /// The first `bit_count` bits of `bytes`.
    #[must_use]
    pub fn new(bytes: impl Into<Vec<u8>>, bit_count: u64) -> Self {
        Self {
            bytes: bytes.into(),
            bit_count,
        }
    }
}
