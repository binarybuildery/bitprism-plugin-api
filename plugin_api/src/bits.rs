//! Reading the bits an input carries, least significant first.

use crate::{GraphInput, ImageInput, ImageSizeInput, RenderInput, ScanInput, TextInput};

/// The packed bits of an input: `bit_count` bits, bit `i` being bit `i % 8` of byte `i / 8`,
/// starting at `base_bit_addr` in the file.
pub trait Bits {
    /// The bytes the bits are packed in.
    fn packed(&self) -> &[u8];

    /// How many of [`Self::packed`]'s bits are the input's.
    fn len(&self) -> u64;

    /// Where in the file the first bit lies.
    fn start(&self) -> u64;

    /// Bit `index`, or `None` past the last.
    fn bit(&self, index: u64) -> Option<bool> {
        if index >= self.len() {
            return None;
        }
        let byte = self.packed().get(usize::try_from(index / 8).ok()?)?;
        Some((byte >> (index % 8)) & 1 == 1)
    }

    /// The `count` bits from `start` as a number, the first the least significant; `None` when
    /// they run past the last bit or `count` is over 64.
    fn read_bits(&self, start: u64, count: u32) -> Option<u64> {
        if count > u64::BITS || start.checked_add(u64::from(count))? > self.len() {
            return None;
        }
        if count == 0 {
            return Some(0);
        }
        let first = usize::try_from(start / 8).ok()?;
        let shift = start % 8;
        let span = usize::try_from((shift + u64::from(count)).div_ceil(8)).ok()?;
        let mut word = [0_u8; 16];
        word[..span].copy_from_slice(self.packed().get(first..first.checked_add(span)?)?);
        let value = u128::from_le_bytes(word) >> shift;
        u64::try_from(value & ((1_u128 << count) - 1)).ok()
    }

    /// The bytes every bit of which is the input's, leaving out a last partial one.
    fn whole_bytes(&self) -> &[u8] {
        let whole = usize::try_from(self.len() / 8).unwrap_or(usize::MAX);
        let packed = self.packed();
        &packed[..whole.min(packed.len())]
    }

    /// The bits start on a byte boundary in the file, so [`Self::whole_bytes`] are file bytes.
    fn byte_aligned(&self) -> bool {
        self.start().is_multiple_of(8)
    }

    /// No bits at all.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

macro_rules! packed_bits {
    ($($input:ty),*) => {$(
        impl Bits for $input {
            fn packed(&self) -> &[u8] {
                &self.bits
            }

            fn len(&self) -> u64 {
                self.bit_count
            }

            fn start(&self) -> u64 {
                self.base_bit_addr
            }
        }
    )*};
}

packed_bits!(
    RenderInput,
    ScanInput,
    GraphInput,
    ImageSizeInput,
    ImageInput,
    TextInput
);

#[cfg(test)]
mod tests;
