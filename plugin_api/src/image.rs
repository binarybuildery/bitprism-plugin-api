//! Leaves of a type shown as an image ([`crate::ShownAs::Image`]): its size read from the leaf's
//! first bits by `image_size`, so its rows are sized before any pixel exists, then its pixels
//! drawn by `image`, off the UI thread. The host scales the image to the data column, keeping its
//! aspect.

use serde::{Deserialize, Serialize};

/// The first bits of an image leaf, starting at `base_bit_addr` in the file, for `image_size`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageSizeInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// These are all of the leaf's bits.
    pub last: bool,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// The size of the image a leaf holds, in pixels, as its first bits tell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSize {
    Known {
        width: u32,
        height: u32,
    },
    /// The size lies further in: the host asks again with this many leading bits, up to a limit.
    NeedMore {
        bit_count: u64,
    },
    /// The leaf holds no image this variant draws; the row says why.
    Invalid {
        reason: String,
    },
}

/// All of an image leaf's bits, starting at `base_bit_addr` in the file, for `image`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
    /// The widest the host draws an image: a wider one may be scaled down to it.
    pub max_width: u32,
    /// The most pixels the host takes; an image with more is refused.
    pub max_pixels: u64,
}

/// What `image` drew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageOutput {
    Image(Image),
    /// The leaf holds no image this variant draws; the row says why.
    Invalid {
        reason: String,
    },
}

/// `width` by `height` pixels, row by row from the top left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    /// [`PixelFormat::bytes_per_pixel`] bytes per pixel, no padding between rows.
    #[serde(with = "serde_bytes")]
    pub pixels: Vec<u8>,
    #[serde(default)]
    pub filter: Filter,
}

/// How a pixel is stored, 8 bits per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PixelFormat {
    Rgba8,
    Rgb8,
    Gray8,
}

impl PixelFormat {
    #[must_use]
    pub const fn bytes_per_pixel(self) -> u32 {
        match self {
            Self::Rgba8 => 4,
            Self::Rgb8 => 3,
            Self::Gray8 => 1,
        }
    }
}

/// How the image is scaled to the data column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    /// Blended between pixels, for photos.
    #[default]
    Smooth,
    /// Each pixel a sharp square, for pixel art and drawn charts.
    Pixelated,
}

bits_input!(ImageSizeInput { last: bool = false });

bits_input!(ImageInput {
    max_width: u32 = u32::MAX,
    max_pixels: u64 = u64::MAX,
});

impl Image {
    /// Smooth unless [`Self::filter`] says otherwise.
    #[must_use]
    pub fn new(width: u32, height: u32, format: PixelFormat, pixels: impl Into<Vec<u8>>) -> Self {
        Self {
            width,
            height,
            format,
            pixels: pixels.into(),
            filter: Filter::Smooth,
        }
    }

    #[must_use]
    pub const fn filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }
}

#[cfg(test)]
mod tests;
