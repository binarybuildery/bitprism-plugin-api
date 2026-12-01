//! What a program wrote to stdout and stderr, in the order written, up to [`MAX_BYTES`].

/// Most bytes kept; a program writing more runs on, its further output dropped.
const MAX_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Each run of bytes written to the same stream.
    pub chunks: Vec<(Stream, Vec<u8>)>,
    /// Output was dropped past [`MAX_BYTES`].
    pub truncated: bool,
    kept: usize,
}

impl Output {
    /// How many more bytes are kept.
    pub const fn room(&self) -> usize {
        MAX_BYTES - self.kept
    }

    pub fn write(&mut self, stream: Stream, bytes: &[u8]) {
        let room = self.room();
        if bytes.len() > room {
            self.truncated = true;
        }
        let bytes = &bytes[..bytes.len().min(room)];
        if bytes.is_empty() {
            return;
        }
        self.kept += bytes.len();
        match self.chunks.last_mut() {
            Some((last, chunk)) if *last == stream => chunk.extend_from_slice(bytes),
            _ => self.chunks.push((stream, bytes.to_vec())),
        }
    }
}

#[cfg(test)]
mod tests;
