//! Leaves of a type shown as text ([`crate::ShownAs::Text`]): lines `text` writes of the whole
//! leaf, off the UI thread, such as what a program prints. The host draws each line in one row,
//! in its own font and theme colors, cut off where the data column ends.

use serde::{Deserialize, Serialize};

use crate::Color;

/// All of a text leaf's bits, starting at `base_bit_addr` in the file, for `text`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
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
#[non_exhaustive]
pub struct TextLine {
    pub spans: Vec<TextSpan>,
}

/// A run of a line's text in one color; `None` keeps the default text color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextSpan {
    pub text: String,
    #[serde(default)]
    pub color: Option<Color>,
}

bits_input!(TextInput {
    max_lines: u64 = u64::MAX,
    max_line_chars: u64 = u64::MAX,
});

impl TextLine {
    #[must_use]
    pub const fn from_spans(spans: Vec<TextSpan>) -> Self {
        Self { spans }
    }

    /// `text` in the default text color.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            spans: vec![TextSpan::new(text)],
        }
    }

    /// Every span of the line in `color`.
    #[must_use]
    pub fn colored(mut self, color: Color) -> Self {
        for span in &mut self.spans {
            span.color = Some(color);
        }
        self
    }
}

impl TextSpan {
    /// `text` in the default text color.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
        }
    }

    #[must_use]
    pub const fn colored(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[cfg(test)]
mod tests;
