//! __NAME__: cells of a fixed size. Starts as 16-bit little-endian numbers that can be typed;
//! replace `decode` and `encode_value` with your format.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Encode, EncodeInput, EncodeOutput, Error, Metadata,
    Plugin, Render, RenderInput, ShownAs,
};

/// Bits in each cell. Changing it later breaks data already typed with the plugin.
const CELL_BITS: u64 = 16;

pub struct __TYPE__;

plugin_api::export!(__TYPE__: Render, Encode);

impl Plugin for __TYPE__ {
    fn metadata() -> Metadata {
        Metadata::new(
            "__NAME__",
            env!("CARGO_PKG_VERSION"),
            ShownAs::Cells(
                Cells::fixed(CELL_BITS)
                    .sample_text("65535")
                    .alignment(Alignment::Right),
            ),
        )
        .input_format("0 to 65535")
        .input_pattern("[0-9]{1,5}")
    }
}

impl Render for __TYPE__ {
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error> {
        let cells = (0..input.len().div_ceil(CELL_BITS))
            .map(|index| {
                let start = index * CELL_BITS;
                let bit_len = (input.len() - start).min(CELL_BITS);
                match input.read_bits(start, CELL_BITS as u32) {
                    Some(value) => Cell::new(bit_len, decode(value)),
                    // The last cell of the data may be short: show what you can.
                    None => Cell::new(bit_len, "?").colored(Color::Muted),
                }
            })
            .collect();
        Ok(cells)
    }
}

impl Encode for __TYPE__ {
    fn encode(input: EncodeInput) -> Result<EncodeOutput, Error> {
        let value = encode_value(input.text.trim())?;
        Ok(EncodeOutput::new(value.to_le_bytes(), CELL_BITS))
    }
}

/// The text of a cell holding `value`, read lowest bit first.
fn decode(value: u64) -> String {
    value.to_string()
}

/// The value typed as `text`; an `Err` shows under the prompt.
fn encode_value(text: &str) -> Result<u16, String> {
    text.parse()
        .map_err(|_| format!("not a number from 0 to 65535: {text:?}"))
}

#[cfg(test)]
mod tests;
