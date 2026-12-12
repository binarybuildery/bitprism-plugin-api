use std::f32::consts::TAU;

use plugin_api::check;

use super::*;

const SIZE: ImageSize = ImageSize::Known {
    width: COLUMNS as u32,
    height: ROWS as u32,
};

/// A WAV of `samples`, each `bits` wide, in `channels`, of format `tag`.
fn wav_file(tag: u16, bits: u16, channels: u16, samples: &[u8]) -> Vec<u8> {
    let frame_bytes = channels * bits / 8;
    let mut file = b"RIFF\0\0\0\0WAVE".to_vec();
    file.extend(b"LIST\x03\0\0\0abc\0");
    file.extend(b"fmt \x10\0\0\0");
    file.extend(tag.to_le_bytes());
    file.extend(channels.to_le_bytes());
    file.extend(8000_u32.to_le_bytes());
    file.extend((8000 * u32::from(frame_bytes)).to_le_bytes());
    file.extend(frame_bytes.to_le_bytes());
    file.extend(bits.to_le_bytes());
    file.extend(b"data");
    file.extend((samples.len() as u32).to_le_bytes());
    file.extend(samples);
    file
}

/// A sine wave with `cycles` periods in every [`WINDOW`] samples, as 16-bit samples.
fn tone(cycles: f32, len: usize) -> Vec<i16> {
    (0..len)
        .map(|n| (16000.0 * (TAU * cycles * n as f32 / WINDOW as f32).sin()) as i16)
        .collect()
}

fn le(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

fn size(bytes: &[u8], variant: &str, last: bool) -> ImageSize {
    let input = ImageSizeInput::new(bytes, bytes.len() as u64 * 8)
        .last(last)
        .variant(variant);
    Spectrogram::image_size(input).unwrap()
}

fn draw(bytes: &[u8], variant: &str) -> ImageOutput {
    let input = ImageInput::new(bytes, bytes.len() as u64 * 8).variant(variant);
    Spectrogram::image(input).unwrap()
}

fn image(bytes: &[u8], variant: &str) -> Image {
    match draw(bytes, variant) {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

fn reason(output: ImageOutput) -> String {
    match output {
        ImageOutput::Invalid { reason } => reason,
        ImageOutput::Image(_) => panic!("drawn"),
    }
}

/// The row of `column` with the most power.
fn loudest_row(decibels: &[f32], column: usize) -> usize {
    (0..ROWS)
        .max_by(|&a, &b| decibels[a * COLUMNS + column].total_cmp(&decibels[b * COLUMNS + column]))
        .unwrap()
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<Spectrogram>().unwrap();
    let names: Vec<_> = Spectrogram::metadata()
        .variants
        .into_iter()
        .map(|variant| variant.name)
        .collect();
    assert_eq!(names, ["WAV", "s16 LE", "s16 BE", "u8", "f32 LE"]);
}

#[test]
fn the_fft_is_the_dft() {
    let size = 16;
    let input: Vec<(f32, f32)> = (0..size)
        .map(|n| ((n * 7 % 5) as f32 - 2.0, (n * 3 % 4) as f32))
        .collect();
    let (mut real, mut imaginary): (Vec<f32>, Vec<f32>) = input.iter().copied().unzip();

    fft::Fft::new(size).transform(&mut real, &mut imaginary);

    for k in 0..size {
        let (mut want_real, mut want_imaginary) = (0.0, 0.0);
        for (n, &(x, y)) in input.iter().enumerate() {
            let angle = -TAU * (k * n) as f32 / size as f32;
            want_real += x * angle.cos() - y * angle.sin();
            want_imaginary += x * angle.sin() + y * angle.cos();
        }
        assert!((real[k] - want_real).abs() < 1e-3, "{k}");
        assert!((imaginary[k] - want_imaginary).abs() < 1e-3, "{k}");
    }
}

#[test]
fn a_tone_is_loudest_in_its_row() {
    let samples = le(&tone(100.0, 20 * WINDOW));

    let decibels = spectrum::decibels(&Audio::raw(&samples, Format::S16Le));

    for column in [0, 500, COLUMNS - 1] {
        assert_eq!(loudest_row(&decibels, column), ROWS - 1 - 100, "{column}");
    }
}

#[test]
fn time_runs_left_to_right() {
    // A low tone, then a high one.
    let mut samples = tone(20.0, 8 * WINDOW);
    samples.extend(tone(300.0, 8 * WINDOW));

    let decibels = spectrum::decibels(&Audio::raw(&le(&samples), Format::S16Le));

    assert_eq!(loudest_row(&decibels, 100), ROWS - 1 - 20);
    assert_eq!(loudest_row(&decibels, COLUMNS - 100), ROWS - 1 - 300);
}

#[test]
fn long_audio_spreads_the_most_windows_over_each_column() {
    // 256 MiB of 8-bit samples: far more than the windows of all columns cover.
    let frames = 256 << 20;
    let per_column = frames / COLUMNS;
    for column in [0, COLUMNS / 2, COLUMNS - 1] {
        let starts: Vec<_> = spectrum::window_starts(column, frames).collect();
        let first = column * per_column;
        assert_eq!(starts.len(), spectrum::WINDOWS_PER_COLUMN);
        assert!(
            starts
                .windows(2)
                .all(|pair| pair[1] - pair[0] == per_column / 16)
        );
        assert!(starts[0] >= first && starts[15] + WINDOW <= first + per_column);
    }
}

#[test]
fn short_audio_has_one_window_a_column_inside_the_samples() {
    let frames = 3 * WINDOW;
    for column in 0..COLUMNS {
        let starts: Vec<_> = spectrum::window_starts(column, frames).collect();
        assert_eq!(starts.len(), 1);
        assert!(starts[0] + WINDOW <= frames);
    }
}

#[test]
fn samples_read_from_minus_one_to_one() {
    assert_eq!(Format::U8.read(&[0]), -1.0);
    assert_eq!(Format::U8.read(&[128]), 0.0);
    assert_eq!(Format::S16Le.read(&[0x00, 0x80]), -1.0);
    assert_eq!(Format::S16Be.read(&[0x40, 0x00]), 0.5);
    assert_eq!(Format::S24Le.read(&[0, 0, 0xC0]), -0.5);
    assert_eq!(Format::S32Le.read(&[0, 0, 0, 0x40]), 0.5);
    assert_eq!(Format::F32Le.read(&0.25_f32.to_le_bytes()), 0.25);
    assert_eq!(Format::F64Le.read(&(-0.75_f64).to_le_bytes()), -0.75);
    assert_eq!(Format::F32Le.read(&f32::NAN.to_le_bytes()), 0.0);
}

#[test]
fn channels_are_mixed() {
    let bytes = le(&[16384, 0, -16384, 16384]);
    let stereo = Audio {
        bytes: &bytes,
        format: Format::S16Le,
        channels: 2,
        frame_bytes: 4,
    };

    assert_eq!(stereo.frames(), 2);
    assert_eq!(stereo.mono(0), 0.25);
    assert_eq!(stereo.mono(1), 0.0);
}

#[test]
fn a_wav_is_drawn_from_its_data_chunk() {
    let file = wav_file(1, 16, 1, &le(&tone(100.0, 4 * WINDOW)));

    assert_eq!(size(&file, WAV, true), SIZE);
    let drawn = image(&file, WAV);
    assert_eq!((drawn.width, drawn.height), (COLUMNS as u32, ROWS as u32));
    assert_eq!(drawn.format, PixelFormat::Rgb8);
}

#[test]
fn wav_formats() {
    let samples = vec![0; 4 * WINDOW * 8];
    for (tag, bits, channels) in [(1, 8, 1), (1, 24, 2), (1, 32, 1), (3, 32, 1), (3, 64, 2)] {
        let file = wav_file(tag, bits, channels, &samples);
        assert_eq!(size(&file, WAV, true), SIZE, "{tag} {bits}");
        image(&file, WAV);
    }
    let mut extensible = wav_file(0xFFFE, 16, 1, &samples);
    // A fmt chunk of 40 bytes, its subformat GUID starting with PCM's tag.
    let fmt = extensible.windows(4).position(|w| w == b"fmt ").unwrap();
    extensible[fmt + 4] = 40;
    let mut extra = vec![0; 24];
    extra[..2].copy_from_slice(&22_u16.to_le_bytes());
    extra[8..10].copy_from_slice(&1_u16.to_le_bytes());
    let fmt_end = fmt + 8 + 16;
    extensible.splice(fmt_end..fmt_end, extra);
    assert_eq!(size(&extensible, WAV, true), SIZE);
}

#[test]
fn a_wav_that_is_not_read_says_why() {
    let samples = vec![0; 4 * WINDOW];
    let invalid = |file: &[u8]| match size(file, WAV, true) {
        ImageSize::Invalid { reason } => reason,
        other => panic!("{other:?}"),
    };

    assert_eq!(
        invalid(b"OggS\0\0\0\0\0\0\0\0\0\0\0\0"),
        "not a WAV: it does not start with RIFF…WAVE"
    );
    assert_eq!(
        invalid(&wav_file(2, 4, 1, &samples)),
        "format 0x0002 is compressed: only PCM and float WAVs are read"
    );
    assert_eq!(
        invalid(&wav_file(1, 12, 1, &samples)),
        "12-bit samples are not read"
    );
    assert_eq!(
        invalid(&wav_file(1, 16, 1, &samples[..100])),
        "50 samples are too few: a spectrogram needs 1024"
    );
    let data_first = b"RIFF\0\0\0\0WAVEdata\x04\0\0\0abcd".to_vec();
    assert_eq!(
        invalid(&data_first),
        "the data chunk comes before the fmt chunk"
    );
}

#[test]
fn asks_for_a_long_wav_header_up_to_a_mib() {
    // A WAV whose first chunk is 2 MiB of something else: its header never fits.
    let mut file = b"RIFF    WAVEJUNK".to_vec();
    file.extend((2_u32 << 20).to_le_bytes());
    file.resize(1 << 20, 0);

    assert_eq!(
        size(&[], WAV, false),
        ImageSize::NeedMore { bit_count: 44 * 8 }
    );
    assert_eq!(
        size(&file[..600 << 10], WAV, false),
        ImageSize::NeedMore { bit_count: 8 << 20 }
    );
    assert_eq!(
        size(&file, WAV, false),
        ImageSize::Invalid {
            reason: "the WAV header runs on past its first MiB".to_owned()
        }
    );
}

#[test]
fn a_cut_off_wav_header_asks_for_more_unless_it_is_all() {
    let file = wav_file(1, 16, 1, &[]);
    let head = &file[..30];

    assert_eq!(
        size(head, WAV, false),
        ImageSize::NeedMore { bit_count: 480 }
    );
    assert_eq!(
        size(head, WAV, true),
        ImageSize::Invalid {
            reason: "the WAV header is cut off".to_owned()
        }
    );
}

#[test]
fn a_wav_cut_off_in_its_data_draws_what_is_there() {
    let mut file = wav_file(1, 16, 1, &le(&tone(10.0, 2 * WINDOW)));
    file.truncate(file.len() - WINDOW);

    image(&file, WAV);
}

#[test]
fn raw_samples_have_no_header() {
    let samples = tone(50.0, 2 * WINDOW);
    let big_endian: Vec<u8> = samples.iter().flat_map(|s| s.to_be_bytes()).collect();

    assert_eq!(size(&big_endian, "s16 BE", true), SIZE);
    image(&big_endian, "s16 BE");
    image(&vec![128; WINDOW], "u8");
    image(&vec![0; 4 * WINDOW], "f32 LE");
    assert_eq!(
        reason(draw(&[0; 100], "s16 LE")),
        "50 samples are too few: a spectrogram needs 1024"
    );
    // Not all of it yet: more may follow.
    assert_eq!(size(&[0; 100], "s16 LE", false), SIZE);
}

#[test]
fn the_sample_draws() {
    let sample = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/chirp.wav"));

    assert_eq!(size(&sample[..64], WAV, false), SIZE);
    image(sample, WAV);
}
