//! __NAME__: cells of any size, cut by one function that `render` and `measure` share. Starts as
//! runs of equal bytes (`00 × 12`); replace `piece` and `text` with your format.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Error, Measure, Metadata, Plugin, Render, RenderInput,
    ScanInput, ShownAs,
};

/// The longest cell in bits, far below a `measure` chunk (256 KiB), so a chunk always holds one.
/// Every piece needs such a cap, idle and junk stretches too.
const MAX_CELL_BITS: u64 = 8 * 4096;

pub struct __TYPE__;

plugin_api::export!(__TYPE__: Render, Measure);

impl Plugin for __TYPE__ {
    fn metadata() -> Metadata {
        Metadata::new(
            "__NAME__",
            env!("CARGO_PKG_VERSION"),
            ShownAs::Cells(Cells::any_size().full_width().alignment(Alignment::Left)),
        )
    }
}

impl Render for __TYPE__ {
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
        let mut cells = Vec::new();
        let mut start = 0;
        // With `last`, every piece ends inside the bits.
        while let Some(bits) = piece(&input, start, true) {
            cells.push(text(&input, start, bits));
            start += bits;
        }
        Ok(cells)
    }
}

impl Measure for __TYPE__ {
    fn measure(input: ScanInput) -> Result<Vec<u64>, Error> {
        let mut lengths = Vec::new();
        let mut start = 0;
        while let Some(bits) = piece(&input, start, input.last) {
            lengths.push(bits);
            start += bits;
        }
        if lengths.is_empty() && !input.is_empty() {
            return Err(format!("a chunk of {} bits holds no whole cell", input.len()).into());
        }
        Ok(lengths)
    }
}

/// The length of the cell starting at bit `start`, read from its own bits only, so BitPrism can
/// start rendering at any cell. With `last` the data ends where `bits` do; without it, `None`
/// means the cell could run past them. `None` too when `start` is past the end.
fn piece(bits: &impl Bits, start: u64, last: bool) -> Option<u64> {
    if start >= bits.len() {
        return None;
    }
    let Some(first) = bits.read_bits(start, 8) else {
        // Fewer than 8 bits left: one short cell, once it is sure no more follow.
        return last.then(|| bits.len() - start);
    };
    let mut end = start + 8;
    while end - start < MAX_CELL_BITS {
        match bits.read_bits(end, 8) {
            Some(byte) if byte == first => end += 8,
            Some(_) => break,
            // Fewer than 8 bits left: the run ends here only if the data does.
            None if last => break,
            None => return None,
        }
    }
    Some(end - start)
}

/// The cell of `len` bits from `start`. Bad data is a cell that says so, never an `Err`.
fn text(bits: &impl Bits, start: u64, len: u64) -> Cell {
    match bits.read_bits(start, 8) {
        Some(byte) => Cell::new(len, format!("{byte:02X} × {}", len / 8)).colored(Color::Series(
            (byte % 16) as u8,
        )),
        None => Cell::new(len, "?").colored(Color::Muted),
    }
}

#[cfg(test)]
mod tests;
