//! IPv4 addresses: four bytes, most significant first.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{API_VERSION, Alignment, Cell, CellColor, EncodeOutput, Metadata};

const CELL_BITS: u64 = 32;

fn plugin_metadata() -> Metadata {
    Metadata {
        api_version: API_VERSION,
        name: "IPv4".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        bits_per_cell: CELL_BITS,
        sample_text: Some("255.255.255.255".to_owned()),
        full_width: false,
        key: Some('i'),
        alignment: Alignment::Left,
        variants: Vec::new(),
        input_format: Some("a.b.c.d".to_owned()),
        input_pattern: Some(r"[0-9]{1,3}(\.[0-9]{1,3}){3}".to_owned()),
    }
}

/// One cell per 32 bits; a shorter tail is a cell of its own.
fn render_cells(bytes: &[u8], bit_count: u64) -> Vec<Cell> {
    (0..bit_count.div_ceil(CELL_BITS))
        .map(|index| {
            let start = index * CELL_BITS;
            let bit_len = (bit_count - start).min(CELL_BITS);
            let byte = (start / 8) as usize;
            match bytes.get(byte..byte + 4) {
                Some([a, b, c, d]) if bit_len == CELL_BITS => {
                    Cell::new(bit_len, format!("{a}.{b}.{c}.{d}"))
                }
                _ => Cell::new(bit_len, "?.?.?.?").colored(CellColor::Muted),
            }
        })
        .collect()
}

fn encode_text(text: &str) -> Result<EncodeOutput, String> {
    Ok(EncodeOutput {
        bytes: parse_ipv4(text)?.to_vec(),
        bit_count: CELL_BITS,
    })
}

/// Parse a dotted-decimal IPv4 string into its four octets.
fn parse_ipv4(text: &str) -> Result<[u8; 4], String> {
    let parts: Vec<&str> = text.trim().split('.').collect();
    if parts.len() != 4 {
        return Err("IPv4 address must have 4 octets".to_owned());
    }
    let mut octets = [0u8; 4];
    for (octet, part) in octets.iter_mut().zip(parts) {
        *octet = part
            .parse::<u8>()
            .map_err(|_| format!("invalid octet: {part:?}"))?;
    }
    Ok(octets)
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

    #[test]
    fn renders_one_cell_per_address_and_a_short_tail() {
        let cells = render_cells(&[192, 168, 1, 1, 10, 0, 0, 1, 7], 72);
        let texts: Vec<_> = cells.iter().map(|c| (c.bit_len, c.text.as_str())).collect();
        assert_eq!(
            texts,
            [(32, "192.168.1.1"), (32, "10.0.0.1"), (8, "?.?.?.?")]
        );
    }

    #[test]
    fn encodes_four_octets() {
        let output = encode_text("192.168.1.1").expect("valid ip");
        assert_eq!(output.bytes, [192, 168, 1, 1]);
        assert_eq!(output.bit_count, CELL_BITS);
    }

    #[test]
    fn metadata_speaks_the_current_api() {
        assert_eq!(plugin_metadata().api_version, API_VERSION);
    }

    #[test]
    fn parses_the_extremes_and_ignores_surrounding_whitespace() {
        for (text, expected) in [
            ("0.0.0.0", [0, 0, 0, 0]),
            ("255.255.255.255", [255, 255, 255, 255]),
            ("  10.0.0.1  ", [10, 0, 0, 1]),
        ] {
            assert_eq!(parse_ipv4(text), Ok(expected), "{text:?}");
        }
    }

    #[test]
    fn encode_rejects_invalid() {
        for text in ["1.2.3", "1.2.3.4.5", "256.0.0.1", "x.y.z.w", ""] {
            assert!(parse_ipv4(text).is_err(), "{text:?}");
        }
    }
}
