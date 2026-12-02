//! What a plugin's `metadata` export answers: its name, and the types it adds and how each is
//! shown.

use serde::{Deserialize, Serialize};

use crate::{API_VERSION, exports};

/// The plugin's name and version, and either the one type it adds ([`Self::new`]) or its
/// variants ([`Self::with_variants`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Metadata {
    /// [`API_VERSION`] the plugin was built against, which BitPrism may be newer than.
    pub api_version: u32,
    /// Unique among loaded plugins; identifies the plugin across versions.
    pub name: String,
    pub version: String,
    /// How the plugin's one type is shown; `None` when it has variants, which each say.
    #[serde(default)]
    pub shown_as: Option<ShownAs>,
    /// The key that, after the keymap's conversion prefix (`c` in the vim keymap), converts the
    /// selection to the plugin's one type, unless the user binds it otherwise. Variants each name
    /// their own.
    #[serde(default)]
    pub key: Option<char>,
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

impl Metadata {
    /// A plugin adding one type, shown as `shown_as`.
    #[must_use]
    pub fn new(name: impl Into<String>, version: impl Into<String>, shown_as: ShownAs) -> Self {
        Self {
            shown_as: Some(shown_as),
            ..Self::bare(name.into(), version.into())
        }
    }

    /// A plugin adding one type per variant.
    #[must_use]
    pub fn with_variants(
        name: impl Into<String>,
        version: impl Into<String>,
        variants: impl IntoIterator<Item = Variant>,
    ) -> Self {
        Self {
            variants: variants.into_iter().collect(),
            ..Self::bare(name.into(), version.into())
        }
    }

    fn bare(name: String, version: String) -> Self {
        Self {
            api_version: API_VERSION,
            name,
            version,
            shown_as: None,
            key: None,
            variants: Vec::new(),
            input_format: None,
            input_pattern: None,
        }
    }

    /// How each of the plugin's types is shown: its one type's, or each variant's.
    pub fn types_shown_as(&self) -> impl Iterator<Item = &ShownAs> {
        self.shown_as
            .iter()
            .chain(self.variants.iter().map(|variant| &variant.shown_as))
    }

    /// See [`Self::key`]; only for a plugin without variants.
    #[must_use]
    pub const fn key(mut self, key: char) -> Self {
        self.key = Some(key);
        self
    }

    /// See [`Self::input_format`].
    #[must_use]
    pub fn input_format(mut self, format: impl Into<String>) -> Self {
        self.input_format = Some(format.into());
        self
    }

    /// See [`Self::input_pattern`].
    #[must_use]
    pub fn input_pattern(mut self, pattern: impl Into<String>) -> Self {
        self.input_pattern = Some(pattern.into());
        self
    }
}

/// One flavour of a plugin's type, e.g. `LE` or `x86 64-bit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Variant {
    pub name: String,
    /// The submenu the type menus file it under, e.g. `ARM`; `None` lists it directly.
    #[serde(default)]
    pub group: Option<String>,
    /// As [`Metadata::key`], for this variant.
    #[serde(default)]
    pub key: Option<char>,
    pub shown_as: ShownAs,
}

impl Variant {
    #[must_use]
    pub fn new(name: impl Into<String>, shown_as: ShownAs) -> Self {
        Self {
            name: name.into(),
            group: None,
            key: None,
            shown_as,
        }
    }

    /// See [`Self::group`].
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// See [`Self::key`].
    #[must_use]
    pub const fn key(mut self, key: char) -> Self {
        self.key = Some(key);
        self
    }
}

/// How a type's leaves are drawn, and the exports that draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShownAs {
    /// As the cells `render` cuts them into.
    Cells(Cells),
    /// As the control-flow graph `graph` builds, the whole leaf one drawing.
    Graph,
    /// As the image `image` draws, the whole leaf one picture across the data column.
    Image,
    /// As the lines `text` writes, the whole leaf one run of rows.
    Text,
}

impl ShownAs {
    /// How the type cuts and lays out its cells, when it is shown as cells.
    #[must_use]
    pub const fn cells(&self) -> Option<&Cells> {
        match self {
            Self::Cells(cells) => Some(cells),
            Self::Graph | Self::Image | Self::Text => None,
        }
    }

    /// The type's bits per cell: `0` for cells of any size, and for a type not shown as cells.
    #[must_use]
    pub const fn bits_per_cell(&self) -> u64 {
        match self.cells() {
            Some(cells) => cells.bits_per_cell,
            None => 0,
        }
    }

    /// The exports that show the type.
    #[must_use]
    pub const fn exports(&self) -> &'static [&'static str] {
        match self {
            Self::Cells(_) => &[exports::RENDER],
            Self::Graph => &[exports::GRAPH],
            Self::Image => &[exports::IMAGE_SIZE, exports::IMAGE],
            Self::Text => &[exports::TEXT],
        }
    }
}

/// How a type shown as [`ShownAs::Cells`] cuts and lays out its cells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Cells {
    /// Bits per cell; `0` means cells of any size, one per row, cut by `render` (and `measure`).
    pub bits_per_cell: u64,
    /// The widest text a cell can show, from which BitPrism sizes cells.
    #[serde(default)]
    pub sample_text: Option<String>,
    /// Each cell takes the whole row.
    #[serde(default)]
    pub full_width: bool,
    #[serde(default)]
    pub alignment: Alignment,
}

impl Cells {
    /// Cells of `bits_per_cell` bits each.
    #[must_use]
    pub const fn fixed(bits_per_cell: u64) -> Self {
        Self {
            bits_per_cell,
            sample_text: None,
            full_width: false,
            alignment: Alignment::Center,
        }
    }

    /// Cells of any size, one per row.
    #[must_use]
    pub const fn any_size() -> Self {
        Self::fixed(0)
    }

    /// See [`Self::sample_text`].
    #[must_use]
    pub fn sample_text(mut self, sample: impl Into<String>) -> Self {
        self.sample_text = Some(sample.into());
        self
    }

    /// See [`Self::full_width`].
    #[must_use]
    pub const fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// See [`Self::alignment`].
    #[must_use]
    pub const fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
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

#[cfg(test)]
mod tests;
