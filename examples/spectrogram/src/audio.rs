//! Samples: how they are stored, and reading them as numbers from -1 to 1.

/// How one sample is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    U8,
    S16Le,
    S16Be,
    S24Le,
    S32Le,
    F32Le,
    F64Le,
}

impl Format {
    #[must_use]
    pub const fn bytes(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::S16Le | Self::S16Be => 2,
            Self::S24Le => 3,
            Self::S32Le | Self::F32Le => 4,
            Self::F64Le => 8,
        }
    }

    /// The sample at the start of `bytes`, from -1 to 1, or 0 for one that is no number.
    #[must_use]
    pub fn read(self, bytes: &[u8]) -> f32 {
        let value = match self {
            Self::U8 => (f32::from(bytes[0]) - 128.0) / 128.0,
            Self::S16Le => f32::from(i16::from_le_bytes(first(bytes))) / 32768.0,
            Self::S16Be => f32::from(i16::from_be_bytes(first(bytes))) / 32768.0,
            // The three bytes as the top of an i32, so the sign comes along.
            Self::S24Le => {
                let [a, b, c] = first(bytes);
                i32::from_le_bytes([0, a, b, c]) as f32 / 2_147_483_648.0
            }
            Self::S32Le => i32::from_le_bytes(first(bytes)) as f32 / 2_147_483_648.0,
            Self::F32Le => f32::from_le_bytes(first(bytes)),
            Self::F64Le => f64::from_le_bytes(first(bytes)) as f32,
        };
        if value.is_finite() { value } else { 0.0 }
    }
}

/// The first `N` of `bytes`.
fn first<const N: usize>(bytes: &[u8]) -> [u8; N] {
    std::array::from_fn(|index| bytes[index])
}

/// Samples in frames of one sample per channel, read without copying them out.
#[derive(Clone, Copy, Debug)]
pub struct Audio<'a> {
    pub bytes: &'a [u8],
    pub format: Format,
    pub channels: usize,
    /// Bytes from one frame to the next, at least `channels` samples.
    pub frame_bytes: usize,
}

impl<'a> Audio<'a> {
    /// One channel of `format` samples, back to back.
    #[must_use]
    pub const fn raw(bytes: &'a [u8], format: Format) -> Self {
        Self {
            bytes,
            format,
            channels: 1,
            frame_bytes: format.bytes(),
        }
    }

    /// Whole frames in `bytes`.
    #[must_use]
    pub const fn frames(&self) -> usize {
        self.bytes.len() / self.frame_bytes
    }

    /// The mean of frame `index`'s channels.
    #[must_use]
    pub fn mono(&self, index: usize) -> f32 {
        let frame = &self.bytes[index * self.frame_bytes..];
        let sum: f32 = (0..self.channels)
            .map(|channel| self.format.read(&frame[channel * self.format.bytes()..]))
            .sum();
        sum / self.channels as f32
    }
}
