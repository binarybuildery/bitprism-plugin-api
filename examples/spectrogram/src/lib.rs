//! A spectrogram of audio: time from left to right, frequency from the bottom up, loudness as
//! color. Reads WAV files (PCM and float), and raw samples of one channel.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

mod audio;
mod fft;
mod spectrum;
mod wav;

use audio::{Audio, Format};
use plugin_api::{
    Bits, Error, Image, ImageInput, ImageOutput, ImageSize, ImageSizeInput, Images, Metadata,
    PixelFormat, Plugin, ShownAs, Variant,
};
use spectrum::{COLUMNS, ROWS, WINDOW};
use wav::NotRead;

const WAV: &str = "WAV";

/// The most `image_size` can ask for, in bits: 1 MiB.
const SIZE_BITS: u64 = 8 << 20;
/// The least it asks for, in bits: a WAV header with nothing before its `data` chunk.
const HEADER_BITS: u64 = 44 * 8;

/// The raw variants, each one channel of samples with no header.
const RAW: [(&str, Format); 4] = [
    ("s16 LE", Format::S16Le),
    ("s16 BE", Format::S16Be),
    ("u8", Format::U8),
    ("f32 LE", Format::F32Le),
];

pub struct Spectrogram;

plugin_api::export!(Spectrogram: Images);

impl Plugin for Spectrogram {
    fn metadata() -> Metadata {
        let raw = RAW
            .iter()
            .map(|(name, _)| Variant::new(*name, ShownAs::Image).group("raw"));
        Metadata::with_variants(
            "Spectrogram",
            env!("CARGO_PKG_VERSION"),
            [Variant::new(WAV, ShownAs::Image)].into_iter().chain(raw),
        )
    }
}

impl Images for Spectrogram {
    /// Always [`COLUMNS`] × [`ROWS`], once the bytes look like enough audio.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error> {
        let reason = match audio(input.whole_bytes(), input.variant.as_deref()) {
            // Twice as much each time, from a header's worth up to what BitPrism hands out.
            Err(NotRead::Short) if !input.last && input.len() < SIZE_BITS => {
                return Ok(ImageSize::NeedMore {
                    bit_count: input.len().saturating_mul(2).clamp(HEADER_BITS, SIZE_BITS),
                });
            }
            Err(NotRead::Short) if !input.last => {
                "the WAV header runs on past its first MiB".to_owned()
            }
            Err(not_read) => not_read.reason(),
            // More may follow, unless this is all of it.
            Ok(audio) if input.last && audio.frames() < WINDOW => too_short(audio.frames()),
            Ok(_) => {
                return Ok(ImageSize::Known {
                    width: COLUMNS as u32,
                    height: ROWS as u32,
                });
            }
        };
        Ok(ImageSize::Invalid { reason })
    }

    fn image(input: ImageInput) -> Result<ImageOutput, Error> {
        let audio = match audio(input.whole_bytes(), input.variant.as_deref()) {
            Ok(audio) if audio.frames() >= WINDOW => audio,
            Ok(audio) => return Ok(invalid(too_short(audio.frames()))),
            Err(not_read) => return Ok(invalid(not_read.reason())),
        };
        let pixels = spectrum::colors(&spectrum::decibels(&audio));
        Ok(ImageOutput::Image(Image::new(
            COLUMNS as u32,
            ROWS as u32,
            PixelFormat::Rgb8,
            pixels,
        )))
    }
}

/// The samples `bytes` hold as `variant`.
fn audio<'a>(bytes: &'a [u8], variant: Option<&str>) -> Result<Audio<'a>, NotRead> {
    if variant == Some(WAV) {
        return Ok(wav::parse(bytes)?.audio(bytes));
    }
    let (_, format) = RAW
        .iter()
        .find(|(name, _)| Some(*name) == variant)
        .ok_or_else(|| format!("unknown variant {variant:?}"))?;
    Ok(Audio::raw(bytes, *format))
}

fn too_short(frames: usize) -> String {
    format!("{frames} samples are too few: a spectrogram needs {WINDOW}")
}

const fn invalid(reason: String) -> ImageOutput {
    ImageOutput::Invalid { reason }
}

#[cfg(test)]
mod tests;
