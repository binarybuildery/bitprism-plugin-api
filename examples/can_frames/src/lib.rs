//! CAN bus frames, read from the bus's bits: one bit per bit time, recessive 1 and dominant 0. Each
//! frame is one cell, written as `candump -L` writes it (`123#DEADBEEF`); each idle stretch is one
//! too. Stuff bits are removed and the CRC checked.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

mod bus;
mod send;

use bus::{Frame, Kind, Piece, Problem};
use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Encode, EncodeInput, EncodeOutput, Error, Measure,
    Metadata, Plugin, Render, RenderInput, ScanInput, ShownAs,
};

pub struct CanFrames;

plugin_api::export!(CanFrames: Render, Measure, Encode);

impl Plugin for CanFrames {
    fn metadata() -> Metadata {
        Metadata::new(
            "CAN frames",
            env!("CARGO_PKG_VERSION"),
            ShownAs::Cells(Cells::any_size().full_width().alignment(Alignment::Left)),
        )
        .input_format("ID#data in hex, e.g. 123#DEADBEEF, 1F334455#11 or 321#R4")
        // Notes after the frame and two spaces, such as `  no ACK`, are let through: the prompt
        // starts with the cell's text.
        .input_pattern(
            r"[0-9A-Fa-f]{3}([0-9A-Fa-f]{5})?#([Rr][0-8]?|([0-9A-Fa-f]{2}\.?){0,8})(  .*)?",
        )
    }
}

impl Render for CanFrames {
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
        let mut cells = Vec::new();
        let mut start = 0;
        // With `last`, every piece ends inside the bits, so there always is one.
        while let Some(piece) = bus::piece(&input, start, true) {
            start += piece.bits;
            cells.push(cell(&piece));
        }
        Ok(cells)
    }
}

impl Measure for CanFrames {
    fn measure(input: ScanInput) -> Result<Vec<u64>, Error> {
        let mut lengths = Vec::new();
        let mut start = 0;
        while let Some(piece) = bus::piece(&input, start, input.last) {
            start += piece.bits;
            lengths.push(piece.bits);
        }
        // BitPrism's chunks are far longer than the longest piece, so one always fits.
        if lengths.is_empty() && !input.is_empty() {
            return Err(format!("a chunk of {} bits is shorter than a frame", input.len()).into());
        }
        Ok(lengths)
    }
}

impl Encode for CanFrames {
    fn encode(input: EncodeInput) -> Result<EncodeOutput, Error> {
        let bits = send::bits(&send::parse(&input.text)?);
        Ok(EncodeOutput::new(send::pack(&bits), bits.len() as u64))
    }
}

/// Everything in one text, notes after the frame: BitPrism draws a cell's detail at a fixed offset
/// meant for short mnemonics, which these texts run past.
fn cell(piece: &Piece) -> Cell {
    let bits = piece.bits;
    match &piece.kind {
        Kind::Idle => Cell::new(bits, format!("idle × {bits}")).colored(Color::Muted),
        Kind::Frame(frame) => frame_cell(bits, frame),
        Kind::Broken { problem, field, id } => {
            let (text, color) = match problem {
                Problem::Stuff => ("stuff error", Color::Critical),
                Problem::Form => ("form error", Color::Critical),
                Problem::Fd => ("CAN FD, not read", Color::Caution),
            };
            Cell::new(bits, format!("{text} {}", place(field, *id))).colored(color)
        }
        Kind::CutOff { field, id } => {
            Cell::new(bits, format!("cut off {}", place(field, *id))).colored(Color::Muted)
        }
    }
}

/// A frame colored by its ID, so frames with the same ID look alike, unless it has a problem.
fn frame_cell(bits: u64, frame: &Frame) -> Cell {
    let crc_ok = frame.crc == frame.sent_crc;
    let color = if !crc_ok {
        Color::Critical
    } else if !frame.acked {
        Color::Caution
    } else {
        Color::Series(series(frame.id))
    };
    let mut notes = Vec::new();
    if !crc_ok {
        notes.push(format!(
            "CRC {:04X}, sent {:04X}",
            frame.crc, frame.sent_crc
        ));
    }
    if !frame.acked {
        notes.push("no ACK".to_owned());
    }
    if frame.dlc > 8 {
        notes.push(format!("DLC {}", frame.dlc));
    }
    let mut text = frame.to_string();
    if !notes.is_empty() {
        text = format!("{text}{}{}", send::NOTES, notes.join(", "));
    }
    Cell::new(bits, text).colored(color)
}

/// One of the 16 series colors for `id`, spread so that nearby IDs differ.
fn series(id: bus::Id) -> u8 {
    let value = match id {
        bus::Id::Base(id) => u32::from(id),
        bus::Id::Extended(id) => id,
    };
    (value.wrapping_mul(0x9E37_79B1) >> 28) as u8
}

/// Where a frame stopped: its field, and its ID when it got that far.
fn place(field: &str, id: Option<bus::Id>) -> String {
    match id {
        Some(id) => format!("in {field} of {id}"),
        None => format!("in {field}"),
    }
}

#[cfg(test)]
mod tests;
