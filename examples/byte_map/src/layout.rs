//! Where each pixel of the map goes: one or two squares side by side, a Hilbert curve through
//! each, so the map is never taller than wide and the data fills at least half of it.

use crate::hilbert;

/// The most pixels a map has: two squares of 512. Longer data puts several bytes in a pixel.
pub const MAX_PIXELS: u64 = 2 * 512 * 512;

// `image_size` asks for one byte more than `MAX_PIXELS`, and BitPrism gives it at most 1 MiB.
const _: () = assert!(MAX_PIXELS < 1 << 20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The side of each square, a power of two, and the map's height.
    pub side: u32,
    /// One or two.
    pub squares: u32,
    pub bytes_per_pixel: u64,
}

impl Layout {
    /// The layout of `len` bytes, at least one.
    #[must_use]
    pub fn of(len: u64) -> Self {
        let bytes_per_pixel = len.div_ceil(MAX_PIXELS).max(1);
        let pixels = len.div_ceil(bytes_per_pixel);
        let mut side: u64 = 1;
        while 2 * side * side < pixels {
            side *= 2;
        }
        Self {
            side: side as u32,
            squares: pixels.div_ceil(side * side) as u32,
            bytes_per_pixel,
        }
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.side * self.squares
    }

    /// The pixel of step `index` along the curve.
    #[must_use]
    pub fn place(&self, index: u32) -> (u32, u32) {
        let per_square = self.side * self.side;
        let (x, y) = hilbert::cell(self.side, index % per_square);
        (x + index / per_square * self.side, y)
    }
}
