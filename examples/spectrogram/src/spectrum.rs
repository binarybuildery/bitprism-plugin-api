//! The spectrogram: time from left to right, frequency from the bottom up, loudness as color.

use std::f32::consts::TAU;

use crate::audio::Audio;
use crate::fft::Fft;

/// Samples in each transform. Half as many frequencies come out of it, one per row.
pub const WINDOW: usize = 1024;
pub const ROWS: usize = WINDOW / 2;
/// Columns, whatever the length, so the size is known before the samples are read.
pub const COLUMNS: usize = 1024;
/// Most transforms averaged into one column; long audio skips between them.
pub const WINDOWS_PER_COLUMN: usize = 16;
/// Decibels below the loudest that still show; quieter is black.
const RANGE_DB: f32 = 90.0;

/// The magma color map, from quiet (black) to loud (pale yellow), at even steps.
const MAGMA: [[u8; 3]; 5] = [
    [0, 0, 4],
    [81, 18, 124],
    [183, 55, 121],
    [252, 137, 97],
    [252, 253, 191],
];

/// Each pixel's power in decibels, row by row from the top (the highest frequency). Needs at least
/// [`WINDOW`] frames.
#[must_use]
pub fn decibels(audio: &Audio) -> Vec<f32> {
    let frames = audio.frames();
    assert!(frames >= WINDOW, "{frames} frames");
    let fft = Fft::new(WINDOW);
    let hann: Vec<f32> = (0..WINDOW)
        .map(|n| 0.5 - 0.5 * (TAU * n as f32 / WINDOW as f32).cos())
        .collect();
    let (mut real, mut imaginary) = (vec![0.0; WINDOW], vec![0.0; WINDOW]);
    let mut pixels = vec![0.0; ROWS * COLUMNS];
    let mut power = vec![0.0_f32; ROWS];
    for column in 0..COLUMNS {
        power.fill(0.0);
        let mut windows = 0;
        for start in window_starts(column, frames) {
            windows += 1;
            for (n, weight) in hann.iter().enumerate() {
                real[n] = audio.mono(start + n) * weight;
            }
            imaginary.fill(0.0);
            fft.transform(&mut real, &mut imaginary);
            for (bin, sum) in power.iter_mut().enumerate() {
                *sum += real[bin] * real[bin] + imaginary[bin] * imaginary[bin];
            }
        }
        for (bin, &sum) in power.iter().enumerate() {
            let row = ROWS - 1 - bin;
            pixels[row * COLUMNS + column] = 10.0 * (sum / windows as f32 + 1e-20).log10();
        }
    }
    pixels
}

/// Where the windows of `column` start, out of `frames`: as many as fit in the frames the column
/// stands for, up to [`WINDOWS_PER_COLUMN`], each centred on an equal share of them.
pub fn window_starts(column: usize, frames: usize) -> impl Iterator<Item = usize> {
    let first = part(column, COLUMNS, frames);
    let span = (part(column + 1, COLUMNS, frames) - first).max(1);
    let windows = (span / WINDOW).clamp(1, WINDOWS_PER_COLUMN);
    (0..windows).map(move |window| {
        let center = first + part(2 * window + 1, 2 * windows, span);
        center.saturating_sub(WINDOW / 2).min(frames - WINDOW)
    })
}

/// `of × index / parts`, worked out in 64 bits: `usize` has 32 in wasm, too few for the product.
fn part(index: usize, parts: usize, of: usize) -> usize {
    (of as u64 * index as u64 / parts as u64) as usize
}

/// `decibels` as RGB, the loudest pixel brightest.
#[must_use]
pub fn colors(decibels: &[f32]) -> Vec<u8> {
    let loudest = decibels.iter().copied().fold(f32::MIN, f32::max);
    decibels
        .iter()
        .flat_map(|&db| magma((db - loudest + RANGE_DB) / RANGE_DB))
        .collect()
}

/// The color of `share`, from 0 to 1, on [`MAGMA`].
fn magma(share: f32) -> [u8; 3] {
    let at = share.clamp(0.0, 1.0) * (MAGMA.len() - 1) as f32;
    let below = (at.floor() as usize).min(MAGMA.len() - 2);
    let t = at - below as f32;
    let (from, to) = (MAGMA[below], MAGMA[below + 1]);
    std::array::from_fn(|channel| {
        let from = f32::from(from[channel]);
        (from + (f32::from(to[channel]) - from) * t).round() as u8
    })
}
