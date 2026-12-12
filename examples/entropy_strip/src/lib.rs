//! The Shannon entropy of each block of bytes, one cell a block, colored by how random it is.
//! Padding, text, code and compressed or encrypted data each fall in a band of their own, so a
//! glance down the strip shows where a file packs its data.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Error, Metadata, Plugin, Render, RenderInput, ShownAs,
    Variant,
};

/// The variants: a block size each, in bytes. Changing a size breaks data already shown with it.
const BLOCKS: [(&str, u64); 3] = [("256 B", 256), ("1 KiB", 1024), ("4 KiB", 4096)];

/// Blocks shorter than this, at the end of the data, say too little to measure.
const MIN_BYTES: u64 = 16;

pub struct EntropyStrip;

plugin_api::export!(EntropyStrip: Render);

impl Plugin for EntropyStrip {
    fn metadata() -> Metadata {
        let variants = BLOCKS.map(|(name, bytes)| {
            Variant::new(
                name,
                ShownAs::Cells(
                    Cells::fixed(bytes * 8)
                        .sample_text("8.00 medium")
                        .alignment(Alignment::Left),
                ),
            )
        });
        Metadata::with_variants("Entropy strip", env!("CARGO_PKG_VERSION"), variants)
    }
}

impl Render for EntropyStrip {
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
        let block = block_bytes(input.variant.as_deref());
        let cell_bits = block * 8;
        let bytes = input.whole_bytes();
        // Every whole block is measured against the same random data; work that out once.
        let random_full = random_entropy(block);
        let cells = (0..input.len().div_ceil(cell_bits))
            .map(|index| {
                let start = index * cell_bits;
                let bit_len = (input.len() - start).min(cell_bits);
                // Only the cell's whole bytes count; the last cell may end in a partial one.
                let from = (index * block) as usize;
                let to = (from + block as usize).min(bytes.len());
                cell(bit_len, &bytes[from.min(to)..to], block, random_full)
            })
            .collect();
        Ok(cells)
    }
}

/// The block size of `variant`, in bytes.
fn block_bytes(variant: Option<&str>) -> u64 {
    BLOCKS
        .iter()
        .find(|(name, _)| Some(*name) == variant)
        .map_or(BLOCKS[0].1, |&(_, bytes)| bytes)
}

/// The cell of `bytes`, a block of `block` bytes or the shorter last one. Random blocks of that
/// size measure `random` on average.
fn cell(bit_len: u64, bytes: &[u8], block: u64, random: f64) -> Cell {
    let len = bytes.len() as u64;
    if len < MIN_BYTES {
        return Cell::new(bit_len, "?").colored(Color::Muted);
    }
    let entropy = entropy(bytes);
    if len < block {
        // Fewer bytes show fewer values, so a short block's band would not compare with the
        // others: show its entropy alone, dimmed.
        return Cell::new(bit_len, format!("{entropy:.2}")).colored(Color::Muted);
    }
    let band = Band::of(entropy, random);
    Cell::new(bit_len, format!("{entropy:.2} {}", band.name())).colored(band.color())
}

/// How random a block is, by its entropy against that of random data of the same length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Band {
    /// Under a bit a byte: padding, or one value repeated.
    Flat,
    /// Few values: text, sparse tables.
    Low,
    /// Many values, unevenly: machine code, packed structures.
    Medium,
    /// Nearly all values: dense code, compressed data with structure left.
    High,
    /// As random as random data: compressed or encrypted.
    Random,
}

impl Band {
    fn of(entropy: f64, random: f64) -> Self {
        if entropy < 1.0 {
            return Self::Flat;
        }
        match entropy / random {
            share if share < 0.65 => Self::Low,
            share if share < 0.85 => Self::Medium,
            share if share < 0.97 => Self::High,
            _ => Self::Random,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Random => "random",
        }
    }

    const fn color(self) -> Color {
        match self {
            Self::Flat => Color::Muted,
            Self::Low => Color::Info,
            Self::Medium => Color::Success,
            Self::High => Color::Caution,
            Self::Random => Color::Critical,
        }
    }
}

/// The Shannon entropy of `bytes`, in bits a byte: 0 for one value repeated, 8 for every value
/// equally often.
fn entropy(bytes: &[u8]) -> f64 {
    let mut counts = [0_u32; 256];
    for &byte in bytes {
        counts[usize::from(byte)] += 1;
    }
    let n = bytes.len() as f64;
    let sum: f64 = counts
        .iter()
        .filter(|&&count| count > 1)
        .map(|&count| f64::from(count) * f64::from(count).log2())
        .sum();
    (n.log2() - sum / n).max(0.0)
}

/// The entropy `n` random bytes have on average. Below 8: 256 bytes can't hold every value
/// equally often, so random blocks of 256 bytes measure about 7.18, and of 4 KiB about 7.95.
///
/// With `c` the count of one value, `E[H] = log2 n − 256 / n · E[c log2 c]`, and `c` is binomial
/// with `n` tries at `1/256`. For blocks up to tens of KiB: past about 180 000 bytes, the chance
/// of `c = 0` underflows.
fn random_entropy(n: u64) -> f64 {
    let (trials, p): (f64, f64) = (n as f64, 1.0 / 256.0);
    let mut chance = (1.0 - p).powf(trials); // of c = 0
    let mut expected = 0.0;
    for c in 1..=n {
        chance *= (trials - (c - 1) as f64) / c as f64 * p / (1.0 - p);
        let c = c as f64;
        expected += chance * c * c.log2();
        // Past the mean, the rest is too unlikely to count.
        if c > trials * p && chance < 1e-12 {
            break;
        }
    }
    trials.log2() - 256.0 / trials * expected
}

#[cfg(test)]
mod tests;
