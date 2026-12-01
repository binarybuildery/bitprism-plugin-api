//! The text header before a binary Netpbm raster: the magic number, the width, the height and,
//! but in a PBM, the largest sample value, apart by whitespace and `#` comments, then one
//! whitespace byte.

/// A header read in whole.
#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    /// The digit after `P`: `b'4'`, `b'5'` or `b'6'`.
    pub magic: u8,
    pub width: u32,
    pub height: u32,
    /// 1 in a PBM.
    pub max_value: u16,
    /// Where the raster starts.
    pub raster_start: usize,
}

/// What the bytes start with.
#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    Header(Header),
    /// The bytes end inside the header.
    Short,
    /// Not a header; why.
    Bad(String),
}

/// The header `bytes` start with; they start with `P` and a digit.
pub fn parse(bytes: &[u8]) -> Parsed {
    let magic = bytes[1];
    let mut reader = Reader { bytes, at: 2 };
    let fields = if magic == b'4' { 2 } else { 3 };
    let mut values = [1_u32; 3];
    for value in values.iter_mut().take(fields) {
        match reader.number() {
            Ok(number) => *value = number,
            Err(parsed) => return parsed,
        }
    }
    let [width, height, max_value] = values;
    if width == 0 || height == 0 {
        return Parsed::Bad(format!("{width}×{height} has no pixels"));
    }
    let Ok(max_value) = u16::try_from(max_value) else {
        return Parsed::Bad(format!("the largest value {max_value} is over 65535"));
    };
    if max_value == 0 {
        return Parsed::Bad("the largest value is 0".to_owned());
    }
    match bytes.get(reader.at) {
        None => Parsed::Short,
        Some(byte) if byte.is_ascii_whitespace() => Parsed::Header(Header {
            magic,
            width,
            height,
            max_value,
            raster_start: reader.at + 1,
        }),
        Some(_) => Parsed::Bad("no whitespace before the pixels".to_owned()),
    }
}

/// Reads the header's numbers from `at` on.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    /// The next number, after whitespace and comments.
    fn number(&mut self) -> Result<u32, Parsed> {
        self.skip_space()?;
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        if self.at == self.bytes.len() {
            return Err(Parsed::Short);
        }
        let digits = &self.bytes[start..self.at];
        if digits.is_empty() {
            return Err(Parsed::Bad(format!(
                "a number was expected at byte {start}"
            )));
        }
        std::str::from_utf8(digits)
            .ok()
            .and_then(|text| text.parse().ok())
            .ok_or_else(|| Parsed::Bad(format!("the number at byte {start} is too large")))
    }

    /// Skips whitespace, and comments from `#` to the end of their line.
    fn skip_space(&mut self) -> Result<(), Parsed> {
        loop {
            match self.bytes.get(self.at) {
                None => return Err(Parsed::Short),
                Some(b'#') => {
                    while self.bytes.get(self.at).is_some_and(|&byte| byte != b'\n') {
                        self.at += 1;
                    }
                }
                Some(byte) if byte.is_ascii_whitespace() => self.at += 1,
                Some(_) => return Ok(()),
            }
        }
    }
}
