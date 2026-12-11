//! __NAME__: lines of text about the data. Starts as the printable strings in it, with their
//! offsets, like `strings -t x`; replace `lines` with your format.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Bits, Color, Error, Metadata, Plugin, ShownAs, Text, TextInput, TextLine, TextOutput, TextSpan,
};

/// The shortest run of printable bytes listed.
const MIN_LEN: usize = 4;

pub struct __TYPE__;

plugin_api::export!(__TYPE__: Text);

impl Plugin for __TYPE__ {
    fn metadata() -> Metadata {
        Metadata::new("__NAME__", env!("CARGO_PKG_VERSION"), ShownAs::Text)
    }
}

impl Text for __TYPE__ {
    /// Runs in the background (5 s, up to 256 MiB of data). Lines past `max_lines` and
    /// characters past `max_line_chars` are dropped by BitPrism, so stop early instead of
    /// building them.
    fn text(input: TextInput) -> Result<TextOutput, Error> {
        let max_lines = usize::try_from(input.max_lines).unwrap_or(usize::MAX);
        let lines = lines(input.whole_bytes(), max_lines);
        if lines.is_empty() {
            // Data with nothing to say is an answer, shown in the row; it is no plugin error.
            return Ok(TextOutput::Invalid {
                reason: format!("no run of {MIN_LEN} printable bytes"),
            });
        }
        Ok(TextOutput::Lines(lines))
    }
}

/// One line per run of printable ASCII: its offset, dimmed, then the text.
fn lines(bytes: &[u8], max_lines: usize) -> Vec<TextLine> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < bytes.len() && lines.len() < max_lines {
        let len = bytes[start..]
            .iter()
            .take_while(|byte| (0x20..0x7F).contains(*byte))
            .count();
        if len >= MIN_LEN {
            let text = String::from_utf8_lossy(&bytes[start..start + len]);
            lines.push(TextLine::from_spans(vec![
                TextSpan::new(format!("{start:8x}  ")).colored(Color::Muted),
                TextSpan::new(text),
            ]));
        }
        start += len.max(1);
    }
    lines
}

#[cfg(test)]
mod tests;
