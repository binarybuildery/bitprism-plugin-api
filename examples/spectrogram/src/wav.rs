//! WAV files: a RIFF header, a `fmt ` chunk saying how samples are stored, and a `data` chunk
//! holding them.

use crate::audio::{Audio, Format};

const PCM: u16 = 1;
const FLOAT: u16 = 3;
/// `WAVE_FORMAT_EXTENSIBLE`: the format is the first two bytes of a GUID further in.
const EXTENSIBLE: u16 = 0xFFFE;

/// Where a WAV file's samples are and how they are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wav {
    pub format: Format,
    pub channels: usize,
    pub frame_bytes: usize,
    /// Where the `data` chunk's samples start.
    pub data_start: usize,
    /// How many bytes of samples the `data` chunk says it holds; a cut-off file holds fewer.
    pub data_len: usize,
}

/// Why there are no samples to read.
#[derive(Debug, PartialEq, Eq)]
pub enum NotRead {
    /// The header goes on past the bytes given.
    Short,
    /// Not audio this plugin reads, and why.
    Bad(String),
}

impl NotRead {
    #[must_use]
    pub fn reason(self) -> String {
        match self {
            Self::Short => "the WAV header is cut off".to_owned(),
            Self::Bad(reason) => reason,
        }
    }
}

impl From<String> for NotRead {
    fn from(reason: String) -> Self {
        Self::Bad(reason)
    }
}

impl Wav {
    /// The samples of the `data` chunk, as far as `bytes` hold them.
    #[must_use]
    pub fn audio<'a>(&self, bytes: &'a [u8]) -> Audio<'a> {
        let start = self.data_start.min(bytes.len());
        let end = start.saturating_add(self.data_len).min(bytes.len());
        Audio {
            bytes: &bytes[start..end],
            format: self.format,
            channels: self.channels,
            frame_bytes: self.frame_bytes,
        }
    }
}

/// The WAV header `bytes` start with.
pub fn parse(bytes: &[u8]) -> Result<Wav, NotRead> {
    let magic = bytes.get(..12).ok_or(NotRead::Short)?;
    if &magic[..4] != b"RIFF" || &magic[8..] != b"WAVE" {
        return Err("not a WAV: it does not start with RIFF…WAVE"
            .to_owned()
            .into());
    }
    let mut stored = None;
    let mut at = 12;
    loop {
        let head = bytes.get(at..at + 8).ok_or(NotRead::Short)?;
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let body = at + 8;
        match &head[..4] {
            b"fmt " => {
                let chunk = bytes.get(body..body + size.min(40)).ok_or(NotRead::Short)?;
                stored = Some(fmt(chunk)?);
            }
            b"data" => {
                let (format, channels, frame_bytes) =
                    stored.ok_or("the data chunk comes before the fmt chunk".to_owned())?;
                return Ok(Wav {
                    format,
                    channels,
                    frame_bytes,
                    data_start: body,
                    data_len: size,
                });
            }
            _ => {}
        }
        // Chunks are padded to an even length.
        at = body.saturating_add(size).saturating_add(size & 1);
    }
}

/// The sample format, channels and frame size a `fmt ` chunk gives.
fn fmt(chunk: &[u8]) -> Result<(Format, usize, usize), String> {
    let field = |at: usize| {
        chunk
            .get(at..at + 2)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
            .ok_or("the fmt chunk is too short".to_owned())
    };
    let mut tag = field(0)?;
    let channels = usize::from(field(2)?);
    let frame_bytes = usize::from(field(12)?);
    let bits = field(14)?;
    if tag == EXTENSIBLE {
        tag = field(24)?;
    }
    let format = match (tag, bits) {
        (PCM, 8) => Format::U8,
        (PCM, 16) => Format::S16Le,
        (PCM, 24) => Format::S24Le,
        (PCM, 32) => Format::S32Le,
        (FLOAT, 32) => Format::F32Le,
        (FLOAT, 64) => Format::F64Le,
        (PCM | FLOAT, _) => return Err(format!("{bits}-bit samples are not read")),
        _ => {
            return Err(format!(
                "format {tag:#06x} is compressed: only PCM and float WAVs are read"
            ));
        }
    };
    if channels == 0 {
        return Err("the WAV has no channels".to_owned());
    }
    if frame_bytes < channels * format.bytes() {
        return Err(format!(
            "frames of {frame_bytes} bytes are too short for {channels} channels"
        ));
    }
    Ok((format, channels, frame_bytes))
}
