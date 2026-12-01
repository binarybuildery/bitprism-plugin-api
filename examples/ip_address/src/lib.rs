//! IPv4 addresses: four bytes, most significant first.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use plugin_api::{
    Alignment, Bits, Cell, Cells, Color, Encode, EncodeInput, EncodeOutput, Metadata, Plugin,
    Render, RenderInput, ShownAs,
};

const CELL_BITS: u64 = 32;

pub struct IpAddress;

plugin_api::export!(IpAddress: Render, Encode);

impl Plugin for IpAddress {
    fn metadata() -> Metadata {
        let cells = Cells::fixed(CELL_BITS)
            .sample_text("255.255.255.255")
            .alignment(Alignment::Left);
        Metadata::new("IPv4", env!("CARGO_PKG_VERSION"), ShownAs::Cells(cells))
            .key('i')
            .input_format("a.b.c.d")
            .input_pattern(r"[0-9]{1,3}(\.[0-9]{1,3}){3}")
    }
}

impl Render for IpAddress {
    /// One cell per 32 bits; a shorter tail is a cell of its own.
    fn render(input: RenderInput) -> Result<Vec<Cell>, String> {
        let bytes = input.whole_bytes();
        let cells = (0..input.len().div_ceil(CELL_BITS))
            .map(|index| {
                let start = index * CELL_BITS;
                let bit_len = (input.len() - start).min(CELL_BITS);
                let byte = (start / 8) as usize;
                match bytes.get(byte..byte + 4) {
                    Some([a, b, c, d]) => Cell::new(bit_len, format!("{a}.{b}.{c}.{d}")),
                    _ => Cell::new(bit_len, "?.?.?.?").colored(Color::Muted),
                }
            })
            .collect();
        Ok(cells)
    }
}

impl Encode for IpAddress {
    fn encode(input: EncodeInput) -> Result<EncodeOutput, String> {
        Ok(EncodeOutput {
            bytes: parse_ipv4(&input.text)?.to_vec(),
            bit_count: CELL_BITS,
        })
    }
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

#[cfg(test)]
mod tests {
    use plugin_api::check;

    use super::*;

    fn render(bytes: &[u8], bit_count: u64) -> Vec<Cell> {
        let input = RenderInput {
            bits: bytes.to_vec(),
            bit_count,
            base_bit_addr: 0,
            variant: None,
        };
        let cells = IpAddress::render(input).unwrap();
        check::cells(&cells, bit_count, CELL_BITS).unwrap();
        cells
    }

    fn encode(text: &str) -> Result<EncodeOutput, String> {
        IpAddress::encode(EncodeInput {
            text: text.to_owned(),
            variant: None,
        })
    }

    #[test]
    fn metadata_is_valid() {
        check::metadata(&IpAddress::metadata()).unwrap();
    }

    #[test]
    fn renders_one_cell_per_address_and_a_short_tail() {
        let cells = render(&[192, 168, 1, 1, 10, 0, 0, 1, 7], 72);
        let texts: Vec<_> = cells.iter().map(|c| (c.bit_len, c.text.as_str())).collect();
        assert_eq!(
            texts,
            [(32, "192.168.1.1"), (32, "10.0.0.1"), (8, "?.?.?.?")]
        );
    }

    #[test]
    fn encodes_four_octets() {
        let output = encode("192.168.1.1").expect("valid ip");
        assert_eq!(output.bytes, [192, 168, 1, 1]);
        assert_eq!(output.bit_count, CELL_BITS);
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
            assert!(encode(text).is_err(), "{text:?}");
        }
    }
}
