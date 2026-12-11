//! A map of any data: each byte one pixel, laid along a Hilbert curve so bytes close together in
//! the data stay close in the picture. Colored by the kind of byte, or by how random the bytes
//! around it are. Text, code, tables, padding and compressed data each make a shape of their own.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

mod color;
mod hilbert;
mod layout;

use layout::Layout;
use plugin_api::{
    Bits, Error, Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, Images,
    Metadata, PixelFormat, Plugin, ShownAs, Variant,
};

const BY_CLASS: &str = "by class";
const BY_ENTROPY: &str = "by entropy";

const NO_BYTES: &str = "there is no whole byte to map";

/// The widest map drawn with sharp pixels; wider ones are scaled down, and blend better.
const PIXELATED_UP_TO: u32 = 512;

pub struct ByteMap;

plugin_api::export!(ByteMap: Images);

impl Plugin for ByteMap {
    fn metadata() -> Metadata {
        Metadata::with_variants(
            "Byte map",
            env!("CARGO_PKG_VERSION"),
            [
                Variant::new(BY_CLASS, ShownAs::Image),
                Variant::new(BY_ENTROPY, ShownAs::Image),
            ],
        )
    }
}

impl Images for ByteMap {
    /// The size follows from the length alone, and stops growing past [`layout::MAX_PIXELS`]
    /// bytes, so this asks for no more than that.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error> {
        let len = input.whole_bytes().len() as u64;
        if len == 0 && input.last {
            return Ok(ImageSize::Invalid {
                reason: NO_BYTES.to_owned(),
            });
        }
        if !input.last && len <= layout::MAX_PIXELS {
            return Ok(ImageSize::NeedMore {
                bit_count: (layout::MAX_PIXELS + 1) * 8,
            });
        }
        let layout = Layout::of(len);
        Ok(ImageSize::Known {
            width: layout.width(),
            height: layout.side,
        })
    }

    fn image(input: ImageInput) -> Result<ImageOutput, Error> {
        let bytes = input.whole_bytes();
        if bytes.is_empty() {
            return Ok(ImageOutput::Invalid {
                reason: NO_BYTES.to_owned(),
            });
        }
        let layout = Layout::of(bytes.len() as u64);
        let colors = match input.variant.as_deref() {
            Some(BY_ENTROPY) => color::by_entropy(bytes, layout.bytes_per_pixel),
            _ => color::by_class(bytes, layout.bytes_per_pixel),
        };
        Ok(ImageOutput::Image(draw(&layout, &colors)))
    }
}

/// `colors`, one per pixel in data order, laid along the curve. Pixels past the data stay clear.
fn draw(layout: &Layout, colors: &[[u8; 3]]) -> Image {
    let (width, height) = (layout.width(), layout.side);
    let format = PixelFormat::Rgba8;
    let size = format.bytes_per_pixel() as usize;
    let mut pixels = vec![0; width as usize * height as usize * size];
    for (index, &[red, green, blue]) in colors.iter().enumerate() {
        let (x, y) = layout.place(index as u32);
        let at = (y as usize * width as usize + x as usize) * size;
        pixels[at..at + size].copy_from_slice(&[red, green, blue, u8::MAX]);
    }
    let filter = if width <= PIXELATED_UP_TO {
        Filter::Pixelated
    } else {
        Filter::Smooth
    };
    Image::new(width, height, format, pixels).filter(filter)
}

#[cfg(test)]
mod tests;
