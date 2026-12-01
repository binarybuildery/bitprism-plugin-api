//! Leaves a variant shows as text ([`crate::ShownAs::Text`]): lines `text` writes of the whole
//! leaf, off the UI thread, such as what a program prints. The host draws each line in one row,
//! in its own font and theme colors, cut off where the data column ends.

use serde::{Deserialize, Serialize};

use crate::CellColor;

/// All of a text leaf's bits, starting at `base_bit_addr` in the file, for `text`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`crate::Metadata::variants`].
    pub variant: Option<String>,
    /// The most lines the host shows; ones past it are left out.
    pub max_lines: u64,
    /// The most characters the host shows of a line; the rest is left out.
    pub max_line_chars: u64,
}

/// What `text` wrote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextOutput {
    Lines(Vec<TextLine>),
    /// The leaf holds nothing this variant writes of; the row says why.
    Invalid {
        reason: String,
    },
}

/// One row of text, in runs of one color each.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextLine {
    pub spans: Vec<TextSpan>,
}

/// A run of a line's text in one color; `None` keeps the default text color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSpan {
    pub text: String,
    #[serde(default)]
    pub color: Option<CellColor>,
}

impl TextLine {
    /// `text` in one color.
    #[must_use]
    pub fn new(text: impl Into<String>, color: Option<CellColor>) -> Self {
        Self {
            spans: vec![TextSpan {
                text: text.into(),
                color,
            }],
        }
    }
}

#[cfg(test)]
mod tests;
