//! Runs of equal bits, one cell each, e.g. `1 × 7`.
//!
//! Variants color cells by their bit or by their run's length.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{API_VERSION, Alignment, Cell, CellColor, EncodeOutput, Metadata, Variant};

const BY_BIT: &str = "by bit";
const BY_LENGTH: &str = "by length";

/// Longest run `encode` writes.
const MAX_RUN: u64 = 1 << 16;

fn plugin_metadata() -> Metadata {
    Metadata {
        api_version: API_VERSION,
        name: "Bit runs".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        bits_per_cell: 0,
        sample_text: None,
        full_width: true,
        key: None,
        alignment: Alignment::Left,
        variants: vec![Variant::new(BY_BIT), Variant::new(BY_LENGTH)],
        input_format: Some("<bit> × <count>, e.g. 1 × 7".to_owned()),
        input_pattern: Some("[01] *[×xX*] *[0-9]{1,5}".to_owned()),
    }
}

fn bit(bytes: &[u8], index: u64) -> bool {
    bytes[(index / 8) as usize] >> (index % 8) & 1 == 1
}

fn render_cells(bytes: &[u8], bit_count: u64, variant: Option<&str>) -> Vec<Cell> {
    let mut cells = Vec::new();
    let mut start = 0;
    while start < bit_count {
        let value = bit(bytes, start);
        let mut end = start + 1;
        while end < bit_count && bit(bytes, end) == value {
            end += 1;
        }
        let len = end - start;
        let color = match variant {
            Some(BY_LENGTH) => CellColor::Series(len.min(16) as u8 - 1),
            _ if value => CellColor::Info,
            _ => CellColor::Muted,
        };
        cells.push(Cell::new(len, format!("{} × {len}", u8::from(value))).colored(color));
        start = end;
    }
    cells
}

/// Parses `<bit> × <count>`, also with `x` or `*` for `×`.
fn encode_text(text: &str) -> Result<EncodeOutput, String> {
    let (value, count) = text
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

#[cfg(target_arch = "wasm32")]
mod exports {
    use extism_pdk::{Error, FnResult, Json, WithReturnCode, plugin_fn};
    use plugin_api::{Cell, EncodeInput, EncodeOutput, Metadata, NamedMsgpack, RenderInput};

    #[plugin_fn]
    pub fn metadata(_: ()) -> FnResult<Json<Metadata>> {
        Ok(Json(super::plugin_metadata()))
    }

    #[plugin_fn]
    pub fn render(
        NamedMsgpack(input): NamedMsgpack<RenderInput>,
    ) -> FnResult<NamedMsgpack<Vec<Cell>>> {
        Ok(NamedMsgpack(super::render_cells(
            &input.bits,
            input.bit_count,
            input.variant.as_deref(),
        )))
    }

    #[plugin_fn]
    pub fn encode(
        NamedMsgpack(input): NamedMsgpack<EncodeInput>,
    ) -> FnResult<NamedMsgpack<EncodeOutput>> {
        super::encode_text(&input.text)
            .map(NamedMsgpack)
            .map_err(|e| WithReturnCode::new(Error::msg(e), 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(bytes: &[u8], bit_count: u64) -> Vec<(u64, String)> {
        render_cells(bytes, bit_count, Some(BY_BIT))
            .into_iter()
            .map(|c| (c.bit_len, c.text))
            .collect()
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
        let by_bit = render_cells(&[0b0000_0001], 8, Some(BY_BIT));
        assert_eq!(by_bit[0].color, Some(CellColor::Info));
        assert_eq!(by_bit[1].color, Some(CellColor::Muted));
        let by_length = render_cells(&[0b0000_0001], 8, Some(BY_LENGTH));
        assert_eq!(by_length[0].color, Some(CellColor::Series(0)));
        assert_eq!(by_length[1].color, Some(CellColor::Series(6)));
    }

    #[test]
    fn encodes_a_run() {
        let ones = encode_text("1 × 11").unwrap();
        assert_eq!((ones.bytes, ones.bit_count), (vec![0xFF, 0b111], 11));
        let zeros = encode_text("0x3").unwrap();
        assert_eq!((zeros.bytes, zeros.bit_count), (vec![0], 3));
    }

    #[test]
    fn encode_rejects_invalid() {
        for text in ["", "2 × 3", "1 × 0", "1 × 70000", "1 × a", "11"] {
            assert!(encode_text(text).is_err(), "{text}");
        }
    }

    #[test]
    fn metadata_speaks_the_current_api() {
        assert_eq!(plugin_metadata().api_version, API_VERSION);
    }
}
