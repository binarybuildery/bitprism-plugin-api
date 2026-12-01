//! Netpbm images, one variant per binary format, each shown as an image: PBM (`P4`, one bit per
//! pixel), PGM (`P5`, gray) and PPM (`P6`, color), with 8- or 16-bit samples.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

mod header;

use header::{Header, Parsed};
use plugin_api::{
    API_VERSION, Alignment, Filter, Image, ImageOutput, ImageSize, Metadata, PixelFormat, ShownAs,
    Variant,
};

/// Each variant's name and the magic number its files start with.
const FORMATS: [(&str, &[u8; 2]); 3] = [("PBM", b"P4"), ("PGM", b"P5"), ("PPM", b"P6")];

/// The widest image drawn with sharp pixels: the host scales an image across the data column, and
/// a small one scaled up that far blurs.
const PIXELATED_UP_TO: u32 = 256;

fn plugin_metadata() -> Metadata {
    Metadata {
        api_version: API_VERSION,
        name: "Netpbm".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        bits_per_cell: 0,
        sample_text: None,
        full_width: true,
        key: None,
        alignment: Alignment::Left,
        variants: FORMATS
            .iter()
            .map(|(name, _)| Variant {
                shown_as: ShownAs::Image,
                ..Variant::new(*name)
            })
            .collect(),
        input_format: None,
        input_pattern: None,
    }
}

/// The magic number of the variant called `variant`.
fn magic_of(variant: Option<&str>) -> Option<&'static [u8; 2]> {
    FORMATS
        .iter()
        .find(|(name, _)| Some(*name) == variant)
        .map(|(_, magic)| *magic)
}

/// The whole bytes of `bit_count` bits packed in `bits`.
fn whole_bytes(bits: &[u8], bit_count: u64) -> &[u8] {
    let len = usize::try_from(bit_count / 8).unwrap_or(usize::MAX);
    &bits[..len.min(bits.len())]
}

/// The header `bytes` start with, if they are the `variant` format.
fn header_of(bytes: &[u8], variant: Option<&str>) -> Result<Parsed, String> {
    let Some(magic) = magic_of(variant) else {
        return Err(format!("unknown format {variant:?}"));
    };
    let name = variant.unwrap_or_default();
    if !bytes.starts_with(magic) {
        return Err(format!("not a {name}: it starts with {}", first_two(bytes)));
    }
    Ok(header::parse(bytes))
}

/// The first two bytes, as text where they are printable.
fn first_two(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(2)
        .map(|&byte| {
            if byte.is_ascii_graphic() {
                char::from(byte).to_string()
            } else {
                format!("\\x{byte:02x}")
            }
        })
        .collect()
}

/// The size of the image `bytes` start; `last` when they are all of the leaf.
fn size(bytes: &[u8], last: bool, variant: Option<&str>) -> ImageSize {
    match header_of(bytes, variant) {
        Ok(Parsed::Header(header)) => ImageSize::Known {
            width: header.width,
            height: header.height,
        },
        Ok(Parsed::Short) if !last => ImageSize::NeedMore {
            bit_count: (bytes.len() as u64 + 1).saturating_mul(16),
        },
        Ok(Parsed::Short) => ImageSize::Invalid {
            reason: "the header is cut off".to_owned(),
        },
        Ok(Parsed::Bad(reason)) | Err(reason) => ImageSize::Invalid { reason },
    }
}

/// The image `bytes` hold, with no more than `max_pixels` pixels.
fn draw(bytes: &[u8], variant: Option<&str>, max_pixels: u64) -> ImageOutput {
    let invalid = |reason: String| ImageOutput::Invalid { reason };
    let header = match header_of(bytes, variant) {
        Ok(Parsed::Header(header)) => header,
        Ok(Parsed::Short) => return invalid("the header is cut off".to_owned()),
        Ok(Parsed::Bad(reason)) | Err(reason) => return invalid(reason),
    };
    let (width, height) = (header.width, header.height);
    if u64::from(width) * u64::from(height) > max_pixels {
        return invalid(format!("{width}×{height} has too many pixels to show"));
    }
    let raster = &bytes[header.raster_start..];
    let drawn = match header.magic {
        b'4' => bitmap(&header, raster),
        _ => samples(&header, raster),
    };
    let Some((format, pixels)) = drawn else {
        return invalid(format!(
            "the pixels are cut off: {width}×{height} needs more than the {} bytes after the header",
            raster.len()
        ));
    };
    let filter = if width <= PIXELATED_UP_TO {
        Filter::Pixelated
    } else {
        Filter::Smooth
    };
    ImageOutput::Image(Image {
        width,
        height,
        format,
        pixels,
        filter,
    })
}

/// A PBM raster: one bit per pixel, 1 black, each row padded to a whole byte.
fn bitmap(header: &Header, raster: &[u8]) -> Option<(PixelFormat, Vec<u8>)> {
    let width = header.width as usize;
    let row_bytes = width.div_ceil(8);
    let rows = raster.get(..row_bytes.checked_mul(header.height as usize)?)?;
    let pixels = rows
        .chunks(row_bytes)
        .flat_map(|row| {
            (0..width).map(move |x| {
                let black = row[x / 8] & (0x80 >> (x % 8)) != 0;
                if black { 0 } else { 255 }
            })
        })
        .collect();
    Some((PixelFormat::Gray8, pixels))
}

/// A PGM or PPM raster: one or three samples per pixel, of one byte, or two (most significant
/// first) when the largest value is above 255, scaled to 0–255.
fn samples(header: &Header, raster: &[u8]) -> Option<(PixelFormat, Vec<u8>)> {
    let (format, channels) = if header.magic == b'6' {
        (PixelFormat::Rgb8, 3)
    } else {
        (PixelFormat::Gray8, 1)
    };
    let sample_bytes = if header.max_value > 255 { 2 } else { 1 };
    let count = (header.width as usize)
        .checked_mul(header.height as usize)?
        .checked_mul(channels)?;
    let raster = raster.get(..count.checked_mul(sample_bytes)?)?;
    let max = u32::from(header.max_value);
    let pixels = raster
        .chunks(sample_bytes)
        .map(|sample| {
            let value = sample
                .iter()
                .fold(0_u32, |value, &byte| value << 8 | u32::from(byte));
            u8::try_from(value.min(max) * 255 / max).unwrap_or(u8::MAX)
        })
        .collect();
    Some((format, pixels))
}

#[cfg(target_arch = "wasm32")]
mod exports {
    use extism_pdk::{FnResult, Json, plugin_fn};
    use plugin_api::{ImageInput, ImageOutput, ImageSize, ImageSizeInput, Metadata, NamedMsgpack};

    #[plugin_fn]
    pub fn metadata(_: ()) -> FnResult<Json<Metadata>> {
        Ok(Json(super::plugin_metadata()))
    }

    #[plugin_fn]
    pub fn image_size(
        NamedMsgpack(input): NamedMsgpack<ImageSizeInput>,
    ) -> FnResult<NamedMsgpack<ImageSize>> {
        let bytes = super::whole_bytes(&input.bits, input.bit_count);
        Ok(NamedMsgpack(super::size(
            bytes,
            input.last,
            input.variant.as_deref(),
        )))
    }

    #[plugin_fn]
    pub fn image(
        NamedMsgpack(input): NamedMsgpack<ImageInput>,
    ) -> FnResult<NamedMsgpack<ImageOutput>> {
        let bytes = super::whole_bytes(&input.bits, input.bit_count);
        Ok(NamedMsgpack(super::draw(
            bytes,
            input.variant.as_deref(),
            input.max_pixels,
        )))
    }
}

#[cfg(test)]
mod tests;
