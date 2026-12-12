//! A digraph of any data: a 256 × 256 square with a pixel for each pair of neighbouring bytes,
//! the first byte across and the byte after it down, brighter the more often the pair occurs.
//! Text, machine code, tables and compressed data each leave a pattern of their own.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Bits, Error, Filter, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, Images,
    Metadata, PixelFormat, Plugin, ShownAs,
};

/// One pixel for each value of a byte, both ways.
const SIDE: u32 = 256;

const TOO_SHORT: &str = "a digraph needs two whole bytes";

/// The magma color map, from rare (dark purple) to the most common pair (pale yellow), at even
/// steps. Pairs that never occur stay black.
const MAGMA: [[u8; 3]; 5] = [
    [0, 0, 4],
    [81, 18, 124],
    [183, 55, 121],
    [252, 137, 97],
    [252, 253, 191],
];

/// Where on the map a pair seen once sits, so that it stays visible next to a pair seen
/// millions of times.
const RAREST: f64 = 0.25;

pub struct Digraph;

plugin_api::export!(Digraph: Images);

impl Plugin for Digraph {
    fn metadata() -> Metadata {
        Metadata::new("Digraph", env!("CARGO_PKG_VERSION"), ShownAs::Image)
    }
}

impl Images for Digraph {
    /// Always 256 × 256, unless the data holds no pair at all.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error> {
        Ok(if input.last && input.whole_bytes().len() < 2 {
            ImageSize::Invalid {
                reason: TOO_SHORT.to_owned(),
            }
        } else {
            ImageSize::Known {
                width: SIDE,
                height: SIDE,
            }
        })
    }

    fn image(input: ImageInput) -> Result<ImageOutput, Error> {
        let bytes = input.whole_bytes();
        if bytes.len() < 2 {
            return Ok(ImageOutput::Invalid {
                reason: TOO_SHORT.to_owned(),
            });
        }
        Ok(ImageOutput::Image(draw(&count_pairs(bytes))))
    }
}

/// How often each pair occurs, in the square's pixel order: the first byte across (x), the
/// byte after it down (y), so at `second * 256 + first`. Up to 256 MiB, so a count fits in a
/// `u32`.
fn count_pairs(bytes: &[u8]) -> Vec<u32> {
    let mut counts = vec![0_u32; (SIDE * SIDE) as usize];
    for pair in bytes.windows(2) {
        counts[usize::from(pair[1]) << 8 | usize::from(pair[0])] += 1;
    }
    counts
}

/// The square, a pixel for each count, from `00` at the top left. Counts are drawn on a log
/// scale, so rare pairs show beside common ones.
fn draw(counts: &[u32]) -> Image {
    let scale = f64::from(counts.iter().copied().max().unwrap_or(0)).ln_1p();
    let format = PixelFormat::Rgb8;
    let size = format.bytes_per_pixel() as usize;
    let mut pixels = vec![0_u8; counts.len() * size];
    for (pixel, &count) in pixels.chunks_exact_mut(size).zip(counts) {
        if count > 0 {
            let share = f64::from(count).ln_1p() / scale;
            pixel.copy_from_slice(&magma(RAREST + (1.0 - RAREST) * share));
        }
    }
    Image::new(SIDE, SIDE, format, pixels).filter(Filter::Pixelated)
}

/// The color at `share` (0 to 1) along [`MAGMA`].
fn magma(share: f64) -> [u8; 3] {
    let at = share.clamp(0.0, 1.0) * (MAGMA.len() - 1) as f64;
    let low = (at as usize).min(MAGMA.len() - 2);
    let along = at - low as f64;
    let (from, to) = (MAGMA[low], MAGMA[low + 1]);
    std::array::from_fn(|channel| {
        let (from, to) = (f64::from(from[channel]), f64::from(to[channel]));
        (from + (to - from) * along).round() as u8
    })
}

#[cfg(test)]
mod tests;
