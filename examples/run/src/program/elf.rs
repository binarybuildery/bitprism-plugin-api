//! A static 64-bit little-endian x86-64 ELF executable, its loadable segments mapped where they
//! ask to be.

use super::LoadError;
use crate::memory::{Memory, page_end};

pub const MAGIC: &[u8; 4] = b"\x7FELF";

const CLASS_64: u8 = 2;
const LITTLE_ENDIAN: u8 = 1;
const TYPE_EXECUTABLE: u16 = 2;
const TYPE_SHARED: u16 = 3;
const MACHINE_X86_64: u16 = 62;
const SEGMENT_LOAD: u32 = 1;
const SEGMENT_INTERPRETER: u32 = 3;
const HEADER_BYTES: usize = 64;
const SEGMENT_HEADER_BYTES: usize = 56;

/// Where a position-independent executable is loaded, as Linux loads one without an interpreter.
const PIE_BASE: u64 = 0x40_0000;

/// An executable ready to start.
pub struct Loaded {
    pub memory: Memory,
    pub entry: u64,
    /// One past the last byte a segment maps, page-aligned: where the heap starts.
    pub end: u64,
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16, LoadError> {
    field(bytes, at).map(u16::from_le_bytes)
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, LoadError> {
    field(bytes, at).map(u32::from_le_bytes)
}

fn u64_at(bytes: &[u8], at: usize) -> Result<u64, LoadError> {
    field(bytes, at).map(u64::from_le_bytes)
}

fn field<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], LoadError> {
    at.checked_add(N)
        .and_then(|end| bytes.get(at..end))
        .and_then(|field| field.try_into().ok())
        .ok_or(LoadError::Truncated)
}

/// One program header's loadable segment.
struct Segment {
    offset: u64,
    address: u64,
    file_size: u64,
    memory_size: u64,
}

pub fn load(bytes: &[u8]) -> Result<Loaded, LoadError> {
    if bytes.len() < HEADER_BYTES {
        return Err(LoadError::Truncated);
    }
    if bytes[4] != CLASS_64 || bytes[5] != LITTLE_ENDIAN {
        return Err(LoadError::Not64BitLittleEndian);
    }
    let kind = u16_at(bytes, 16)?;
    let base = match kind {
        TYPE_EXECUTABLE => 0,
        TYPE_SHARED => PIE_BASE,
        _ => return Err(LoadError::NotExecutable(kind)),
    };
    let machine = u16_at(bytes, 18)?;
    if machine != MACHINE_X86_64 {
        return Err(LoadError::NotX86_64(machine));
    }
    let entry = u64_at(bytes, 24)?.wrapping_add(base);
    let table = u64_at(bytes, 32)?;
    let entry_size = usize::from(u16_at(bytes, 54)?);
    let count = usize::from(u16_at(bytes, 56)?);
    if count > 0 && entry_size < SEGMENT_HEADER_BYTES {
        return Err(LoadError::Truncated);
    }
    let mut memory = Memory::default();
    let mut end = 0;
    for index in 0..count {
        let header = usize::try_from(table)
            .ok()
            .and_then(|table| table.checked_add(index * entry_size))
            .ok_or(LoadError::Truncated)?;
        match u32_at(bytes, header)? {
            SEGMENT_INTERPRETER => return Err(LoadError::Dynamic),
            SEGMENT_LOAD => {}
            _ => continue,
        }
        let segment = Segment {
            offset: u64_at(bytes, header + 8)?,
            address: u64_at(bytes, header + 16)?.wrapping_add(base),
            file_size: u64_at(bytes, header + 32)?,
            memory_size: u64_at(bytes, header + 40)?,
        };
        let contents = usize::try_from(segment.offset)
            .ok()
            .zip(usize::try_from(segment.file_size).ok())
            .and_then(|(start, len)| bytes.get(start..start.checked_add(len)?))
            .ok_or(LoadError::SegmentOutside(index))?;
        let size = segment.memory_size.max(segment.file_size);
        memory
            .map(segment.address, size)
            .map_err(|_| LoadError::TooLarge)?;
        memory
            .write(segment.address, contents)
            .expect("the segment's pages were just mapped");
        end = end.max(page_end(segment.address.saturating_add(size)));
    }
    Ok(Loaded { memory, entry, end })
}
