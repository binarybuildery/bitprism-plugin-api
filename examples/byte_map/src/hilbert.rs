//! The Hilbert curve: a path through every cell of a square that keeps bytes close in the data
//! close in the picture.

/// The cell at step `d` of the curve through a `side` × `side` square, `side` a power of two. It
/// starts at the top left `(0, 0)` and ends at the top right `(side - 1, 0)`, so squares laid
/// side by side join into one path.
#[must_use]
pub fn cell(side: u32, d: u32) -> (u32, u32) {
    let (mut x, mut y) = (0, 0);
    let mut rest = d;
    let mut size = 1;
    while size < side {
        let right = 1 & (rest / 2);
        let down = 1 & (rest ^ right);
        if down == 0 {
            if right == 1 {
                x = size - 1 - x;
                y = size - 1 - y;
            }
            (x, y) = (y, x);
        }
        x += size * right;
        y += size * down;
        rest /= 4;
        size *= 2;
    }
    (x, y)
}
