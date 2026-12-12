//! The bit planes of any data: for each bit of a byte, a black-and-white picture of that bit in
//! every byte, a row of bytes to a row of pixels. Columns of a table, flags, counters and
//! alignment show up as stripes; text, code and noise each have a texture of their own.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Bits, Error, Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, Images,
    Metadata, PixelFormat, Plugin, ShownAs, Variant,
};

/// The variants: bytes a row. Changing a name breaks data already shown with it.
const WIDTHS: [(&str, u64); 6] = [
    ("width 16", 16),
    ("width 32", 32),
    ("width 64", 64),
    ("width 128", 128),
    ("width 256", 256),
    ("width 512", 512),
];

/// The most `image_size` can ask for, in bytes.
const SIZE_BYTES: u64 = 1 << 20;

/// Planes side by side, and above each other: bits 7 to 4 on top, 3 to 0 below.
const ACROSS: u64 = 4;
const DOWN: u64 = 2;

/// The widest picture drawn with sharp pixels; wider ones are scaled down, and blend better.
const PIXELATED_UP_TO: u64 = 1024;

const SET: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 255];

const NO_BYTES: &str = "there is no whole byte to draw";

pub struct BitPlanes;

plugin_api::export!(BitPlanes: Images);

impl Plugin for BitPlanes {
    fn metadata() -> Metadata {
        Metadata::with_variants(
            "Bit planes",
            env!("CARGO_PKG_VERSION"),
            WIDTHS.map(|(name, _)| Variant::new(name, ShownAs::Image)),
        )
    }
}

impl Images for BitPlanes {
    /// The size follows from the length alone, and stops growing at [`Layout::most_bytes`],
    /// at most 1 MiB, so this asks for no more than that.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error> {
        let width = width_of(input.variant.as_deref());
        let len = input.whole_bytes().len() as u64;
        let most = Layout::most_bytes(width);
        if !input.last && len < most {
            return Ok(ImageSize::NeedMore {
                bit_count: most * 8,
            });
        }
        if len == 0 {
            return Ok(ImageSize::Invalid {
                reason: NO_BYTES.to_owned(),
            });
        }
        let layout = Layout::of(width, len);
        Ok(ImageSize::Known {
            width: layout.image_width() as u32,
            height: layout.image_height() as u32,
        })
    }

    fn image(input: ImageInput) -> Result<ImageOutput, Error> {
        let bytes = input.whole_bytes();
        if bytes.is_empty() {
            return Ok(ImageOutput::Invalid {
                reason: NO_BYTES.to_owned(),
            });
        }
        let layout = Layout::of(width_of(input.variant.as_deref()), bytes.len() as u64);
        Ok(ImageOutput::Image(draw(&layout, bytes)))
    }
}

/// The bytes a row of `variant`.
fn width_of(variant: Option<&str>) -> u64 {
    WIDTHS
        .iter()
        .find(|(name, _)| Some(*name) == variant)
        .map_or(WIDTHS[0].1, |&(_, width)| width)
}

/// Where the planes go. All in `u64`: `usize` is 32 bits in wasm.
struct Layout {
    /// Bytes a row, and pixels a plane is wide.
    width: u64,
    /// Rows of bytes drawn, and pixels a plane is tall.
    rows: u64,
    /// Bytes drawn: the data's, up to [`Self::most_bytes`].
    bytes: u64,
}

impl Layout {
    /// The most bytes drawn `width` bytes wide; the rest of the data is left out. At most eight
    /// rows for each byte of width, so the picture is at most four times as tall as it is wide,
    /// and no more bytes in all than `image_size` can read.
    fn most_bytes(width: u64) -> u64 {
        width * (8 * width).min(SIZE_BYTES / width)
    }

    fn of(width: u64, len: u64) -> Self {
        let bytes = len.min(Self::most_bytes(width));
        Self {
            width,
            rows: bytes.div_ceil(width),
            bytes,
        }
    }

    /// Clear pixels between planes.
    fn gutter(&self) -> u64 {
        (self.width / 16).max(2)
    }

    fn image_width(&self) -> u64 {
        ACROSS * self.width + (ACROSS - 1) * self.gutter()
    }

    fn image_height(&self) -> u64 {
        DOWN * self.rows + (DOWN - 1) * self.gutter()
    }

    /// The top left pixel of the plane of `bit`.
    fn corner(&self, bit: u32) -> (u64, u64) {
        let tile = u64::from(7 - bit);
        (
            tile % ACROSS * (self.width + self.gutter()),
            tile / ACROSS * (self.rows + self.gutter()),
        )
    }
}

/// Every plane of the first `layout.bytes` of `bytes`. Gutters, and the end of the last row
/// past the data, stay clear.
fn draw(layout: &Layout, bytes: &[u8]) -> Image {
    let (width, height) = (layout.image_width(), layout.image_height());
    let format = PixelFormat::Rgba8;
    let size = format.bytes_per_pixel() as usize;
    let mut pixels = vec![0_u8; (width * height) as usize * size];
    let corners: [(u64, u64); 8] = std::array::from_fn(|bit| layout.corner(bit as u32));
    let rows = bytes[..layout.bytes as usize].chunks(layout.width as usize);
    for (y, row) in (0_u64..).zip(rows) {
        for (bit, &(left, top)) in corners.iter().enumerate() {
            let start = ((top + y) * width + left) as usize * size;
            let line = &mut pixels[start..start + row.len() * size];
            for (pixel, &byte) in line.chunks_exact_mut(size).zip(row) {
                pixel.copy_from_slice(if byte >> bit & 1 == 1 { &SET } else { &CLEAR });
            }
        }
    }
    let filter = if width <= PIXELATED_UP_TO {
        Filter::Pixelated
    } else {
        Filter::Smooth
    };
    Image::new(width as u32, height as u32, format, pixels).filter(filter)
}

#[cfg(test)]
mod tests;
