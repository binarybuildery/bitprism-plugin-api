//! A color for each pixel's bytes.

/// Colors of the byte classes, as binvis.io draws them.
const ZERO: [u8; 3] = [0, 0, 0];
const ALL_ONES: [u8; 3] = [255, 255, 255];
const PRINTABLE: [u8; 3] = [55, 126, 184];
const CONTROL: [u8; 3] = [77, 175, 74];
const HIGH: [u8; 3] = [228, 26, 28];

/// Bytes around a pixel whose entropy it shows, unless the pixel holds more.
const ENTROPY_WINDOW: u64 = 64;

/// The magma color map, from no entropy (black) to all (pale yellow), at even steps.
const MAGMA: [[u8; 3]; 5] = [
    [0, 0, 4],
    [81, 18, 124],
    [183, 55, 121],
    [252, 137, 97],
    [252, 253, 191],
];

/// The class color of `byte`: zero, all ones, printable ASCII, other ASCII, or above ASCII.
#[must_use]
pub const fn class(byte: u8) -> [u8; 3] {
    match byte {
        0x00 => ZERO,
        0xFF => ALL_ONES,
        0x20..=0x7E => PRINTABLE,
        0x01..=0x1F | 0x7F => CONTROL,
        0x80..=0xFE => HIGH,
    }
}

/// One color per `per_pixel` bytes: the mean of their class colors.
#[must_use]
pub fn by_class(bytes: &[u8], per_pixel: u64) -> Vec<[u8; 3]> {
    bytes
        .chunks(per_pixel as usize)
        .map(|chunk| {
            let mut sum = [0_u64; 3];
            for &byte in chunk {
                for (total, channel) in sum.iter_mut().zip(class(byte)) {
                    *total += u64::from(channel);
                }
            }
            sum.map(|total| (total / chunk.len() as u64) as u8)
        })
        .collect()
}

/// One color per `per_pixel` bytes: the Shannon entropy of the bytes around them, at least
/// [`ENTROPY_WINDOW`], as a share of the most those bytes can have.
#[must_use]
pub fn by_entropy(bytes: &[u8], per_pixel: u64) -> Vec<[u8; 3]> {
    let window = per_pixel.max(ENTROPY_WINDOW);
    let windows = windows(bytes.len() as u64, per_pixel, window);
    let c_log_c = c_log_c(window);
    // Windows that do not overlap are cheaper to count afresh than to slide.
    let sums = if per_pixel >= window {
        counted(bytes, windows, &c_log_c)
    } else {
        slid(bytes, windows, &c_log_c)
    };
    sums.into_iter()
        .map(|(n, sum)| {
            let n = n as f64;
            let entropy = n.log2() - sum / n;
            let most = n.min(256.0).log2().max(1.0);
            magma(entropy / most)
        })
        .collect()
}

/// The bytes around each pixel: `window` of them centred on its own, kept inside the data, so
/// each window starts no later than the one before ended.
fn windows(len: u64, per_pixel: u64, window: u64) -> impl Iterator<Item = (u64, u64)> {
    (0..len.div_ceil(per_pixel)).map(move |pixel| {
        let center = pixel * per_pixel + per_pixel / 2;
        let start = center
            .saturating_sub(window / 2)
            .min(len.saturating_sub(window));
        (start, (start + window).min(len))
    })
}

/// Each window's length, and the sum of `c log2 c` over the counts of its bytes.
type Sums = Vec<(u64, f64)>;

/// `c log2 c` for every count up to `most`.
fn c_log_c(most: u64) -> Vec<f64> {
    (0..=most)
        .map(|count| {
            let count = count as f64;
            if count == 0.0 {
                0.0
            } else {
                count * count.log2()
            }
        })
        .collect()
}

/// The [`Sums`] of `windows`, each counted afresh.
fn counted(bytes: &[u8], windows: impl Iterator<Item = (u64, u64)>, c_log_c: &[f64]) -> Sums {
    let mut counts = [0_usize; 256];
    windows
        .map(|(start, end)| {
            counts.fill(0);
            for &byte in &bytes[start as usize..end as usize] {
                counts[usize::from(byte)] += 1;
            }
            (
                end - start,
                counts.iter().map(|&count| c_log_c[count]).sum(),
            )
        })
        .collect()
}

/// As [`counted`], keeping the sum as bytes enter and leave the window.
fn slid(bytes: &[u8], windows: impl Iterator<Item = (u64, u64)>, c_log_c: &[f64]) -> Sums {
    let mut counts = [0_usize; 256];
    let mut sum = 0.0;
    let (mut low, mut high) = (0, 0);
    // How the sum changes as `byte` enters (`up`) or leaves the window.
    let mut change = |byte: u8, up: bool| {
        let count = &mut counts[usize::from(byte)];
        let before = c_log_c[*count];
        *count = if up { *count + 1 } else { *count - 1 };
        c_log_c[*count] - before
    };
    windows
        .map(|(start, end)| {
            // Leaving first never leaves bytes that did not enter, and the window never holds
            // more than its length.
            while low < start {
                sum += change(bytes[low as usize], false);
                low += 1;
            }
            while high < end {
                sum += change(bytes[high as usize], true);
                high += 1;
            }
            (high - low, sum)
        })
        .collect()
}

/// The color of `share`, from 0 to 1, on [`MAGMA`].
fn magma(share: f64) -> [u8; 3] {
    let at = share.clamp(0.0, 1.0) * (MAGMA.len() - 1) as f64;
    let below = (at.floor() as usize).min(MAGMA.len() - 2);
    let t = at - below as f64;
    let (from, to) = (MAGMA[below], MAGMA[below + 1]);
    std::array::from_fn(|channel| {
        let from = f64::from(from[channel]);
        (from + (f64::from(to[channel]) - from) * t).round() as u8
    })
}

#[cfg(test)]
mod tests;
