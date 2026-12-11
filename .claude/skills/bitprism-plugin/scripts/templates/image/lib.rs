//! __NAME__: an image. Starts as the first 64 KiB of the data as gray pixels, 256 to a row;
//! replace `size_of` and `draw` with your format.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Bits, Error, Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, Images,
    Metadata, PixelFormat, Plugin, ShownAs,
};

const WIDTH: u32 = 256;
/// Bytes drawn: what `image_size` sees first, so the size follows from those bytes alone.
const MAX_BYTES: usize = 64 * 1024;

pub struct __TYPE__;

plugin_api::export!(__TYPE__: Images);

impl Plugin for __TYPE__ {
    fn metadata() -> Metadata {
        Metadata::new("__NAME__", env!("CARGO_PKG_VERSION"), ShownAs::Image)
    }
}

impl Images for __TYPE__ {
    /// Runs while drawing (80 ms): read only what the size needs. Ask for more with `NeedMore`
    /// (up to 1 MiB in all), and never again without asking for more than you got.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error> {
        Ok(match size_of(input.whole_bytes()) {
            Ok((width, height)) => ImageSize::Known { width, height },
            Err(reason) => ImageSize::Invalid { reason },
        })
    }

    /// Runs in the background (5 s, up to 256 MiB of data).
    fn image(input: ImageInput) -> Result<ImageOutput, Error> {
        Ok(match draw(input.whole_bytes()) {
            Ok(image) => ImageOutput::Image(image),
            Err(reason) => ImageOutput::Invalid { reason },
        })
    }
}

/// The picture's size, from the first bytes of the data. Data that is no picture is an
/// `Err(reason)`, which the row shows; it is no plugin error.
fn size_of(bytes: &[u8]) -> Result<(u32, u32), String> {
    let shown = bytes.len().min(MAX_BYTES);
    if shown == 0 {
        return Err("there is no whole byte to draw".to_owned());
    }
    Ok((WIDTH, shown.div_ceil(WIDTH as usize) as u32))
}

fn draw(bytes: &[u8]) -> Result<Image, String> {
    let (width, height) = size_of(bytes)?;
    let mut pixels = bytes[..bytes.len().min(MAX_BYTES)].to_vec();
    pixels.resize(width as usize * height as usize, 0);
    Ok(Image::new(width, height, PixelFormat::Gray8, pixels).filter(Filter::Pixelated))
}

#[cfg(test)]
mod tests;
