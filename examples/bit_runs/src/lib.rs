//! Runs of equal bits, one cell each, e.g. `1 × 7`.
//!
//! Variants color cells by their bit or by their run's length.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Encode, EncodeInput, EncodeOutput, Metadata, Plugin,
    Render, RenderInput, ShownAs, Variant,
};

const BY_BIT: &str = "by bit";
const BY_LENGTH: &str = "by length";

/// Longest run `encode` writes.
const MAX_RUN: u64 = 1 << 16;

pub struct BitRuns;

plugin_api::export!(BitRuns: Render, Encode);

impl Plugin for BitRuns {
    fn metadata() -> Metadata {
        let cells = || ShownAs::Cells(Cells::any_size().full_width().alignment(Alignment::Left));
        Metadata::with_variants(
            "Bit runs",
            env!("CARGO_PKG_VERSION"),
            [
                Variant::new(BY_BIT, cells()),
                Variant::new(BY_LENGTH, cells()),
            ],
        )
        .input_format("<bit> × <count>, e.g. 1 × 7")
        .input_pattern("[01] *[×xX*] *[0-9]{1,5}")
    }
}

impl Render for BitRuns {
    fn render(input: RenderInput) -> Result<Vec<Cell>, String> {
        let mut cells = Vec::new();
        let mut start = 0;
        while let Some(value) = input.bit(start) {
            let mut end = start + 1;
            while input.bit(end) == Some(value) {
                end += 1;
            }
            let len = end - start;
            let color = match input.variant.as_deref() {
                Some(BY_LENGTH) => Color::Series(len.min(16) as u8 - 1),
                _ if value => Color::Info,
                _ => Color::Muted,
            };
            cells.push(Cell::new(len, format!("{} × {len}", u8::from(value))).colored(color));
            start = end;
        }
        Ok(cells)
    }
}

impl Encode for BitRuns {
    /// Parses `<bit> × <count>`, also with `x` or `*` for `×`.
    fn encode(input: EncodeInput) -> Result<EncodeOutput, String> {
        let (value, count) = input
            .text
            .split_once(['×', 'x', 'X', '*'])
            .ok_or("expected <bit> × <count>, e.g. 1 × 7")?;
        let value = match value.trim() {
            "0" => false,
            "1" => true,
            other => return Err(format!("bit must be 0 or 1, not {other:?}")),
        };
        let count: u64 = count
            .trim()
            .parse()
            .map_err(|_| format!("invalid count: {:?}", count.trim()))?;
        if !(1..=MAX_RUN).contains(&count) {
            return Err(format!("count must be 1 to {MAX_RUN}"));
        }
        let mut bytes = vec![if value { 0xFF } else { 0 }; count.div_ceil(8) as usize];
        if value && !count.is_multiple_of(8) {
            *bytes.last_mut().unwrap() = (1 << (count % 8)) - 1;
        }
        Ok(EncodeOutput {
            bytes,
            bit_count: count,
        })
    }
}

#[cfg(test)]
mod tests {
    use plugin_api::check;

    use super::*;

    fn render(bytes: &[u8], bit_count: u64, variant: &str) -> Vec<Cell> {
        let input = RenderInput {
            bits: bytes.to_vec(),
            bit_count,
            base_bit_addr: 0,
            variant: Some(variant.to_owned()),
        };
        let cells = BitRuns::render(input).unwrap();
        check::cells(&cells, bit_count, 0).unwrap();
        cells
    }

    fn runs(bytes: &[u8], bit_count: u64) -> Vec<(u64, String)> {
        render(bytes, bit_count, BY_BIT)
            .into_iter()
            .map(|c| (c.bit_len, c.text))
            .collect()
    }

    fn encode(text: &str) -> Result<EncodeOutput, String> {
        BitRuns::encode(EncodeInput {
            text: text.to_owned(),
            variant: Some(BY_BIT.to_owned()),
        })
    }

    #[test]
    fn metadata_is_valid() {
        check::metadata(&BitRuns::metadata()).unwrap();
    }

    #[test]
    fn splits_bits_into_runs_least_significant_first() {
        assert_eq!(
            runs(&[0b1110_0011], 8),
            [
                (2, "1 × 2".into()),
                (3, "0 × 3".into()),
                (3, "1 × 3".into())
            ]
        );
    }

    #[test]
    fn a_run_crosses_bytes_and_stops_at_bit_count() {
        assert_eq!(runs(&[0xFF, 0x0F], 11), [(11, "1 × 11".into())]);
    }

    #[test]
    fn colors_by_bit_or_by_length() {
        let by_bit = render(&[0b0000_0001], 8, BY_BIT);
        assert_eq!(by_bit[0].color, Some(Color::Info));
        assert_eq!(by_bit[1].color, Some(Color::Muted));
        let by_length = render(&[0b0000_0001], 8, BY_LENGTH);
        assert_eq!(by_length[0].color, Some(Color::Series(0)));
        assert_eq!(by_length[1].color, Some(Color::Series(6)));
    }

    #[test]
    fn encodes_a_run() {
        let ones = encode("1 × 11").unwrap();
        assert_eq!((ones.bytes, ones.bit_count), (vec![0xFF, 0b111], 11));
        let zeros = encode("0x3").unwrap();
        assert_eq!((zeros.bytes, zeros.bit_count), (vec![0], 3));
    }

    #[test]
    fn encode_rejects_invalid() {
        for text in ["", "2 × 3", "1 × 0", "1 × 70000", "1 × a", "11"] {
            assert!(encode(text).is_err(), "{text}");
        }
    }
}
