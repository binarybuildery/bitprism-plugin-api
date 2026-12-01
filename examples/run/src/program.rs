//! A leaf's bytes made ready to run: a static x86-64 ELF executable started at its entry point,
//! or plain code called as a function at its first byte, mapped at its offset in the file.

mod elf;

use std::fmt;

use crate::cpu::Cpu;
use crate::linux::Linux;
use crate::memory::{Memory, page_end};

/// One past the top of the stack.
const STACK_TOP: u64 = 0x7FFF_FFFF_0000;
const STACK_BYTES: u64 = 1 << 20;

/// Where plain code returns to when it is done: no page maps it.
const RETURN_ADDRESS: u64 = 0x7FFF_FFFF_F000;

/// What `rsp` points at when an executable starts: `argc` 0, then an empty `argv`, `envp` and
/// auxiliary vector, all zeros.
const START_FRAME_BYTES: u64 = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    Truncated,
    Not64BitLittleEndian,
    NotX86_64(u16),
    NotExecutable(u16),
    Dynamic,
    SegmentOutside(usize),
    TooLarge,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("the ELF header is cut short"),
            Self::Not64BitLittleEndian => f.write_str("only 64-bit little-endian ELF files run"),
            Self::NotX86_64(machine) => write!(f, "this ELF is for machine {machine}, not x86-64"),
            Self::NotExecutable(kind) => write!(f, "ELF type {kind} is not an executable"),
            Self::Dynamic => f.write_str("it needs a dynamic loader; only static executables run"),
            Self::SegmentOutside(index) => {
                write!(f, "segment {index} lies past the end of the file")
            }
            Self::TooLarge => f.write_str("it needs more memory than a run gets"),
        }
    }
}

pub fn load(bytes: &[u8], file_offset: u64) -> Result<Cpu, LoadError> {
    if bytes.starts_with(elf::MAGIC) {
        let loaded = elf::load(bytes)?;
        let mut memory = loaded.memory;
        map_stack(&mut memory)?;
        let stack_pointer = STACK_TOP - START_FRAME_BYTES;
        return Ok(Cpu::new(
            memory,
            Linux::new(loaded.end),
            loaded.entry,
            stack_pointer,
        ));
    }
    let mut memory = Memory::default();
    let len = bytes.len() as u64;
    memory
        .map(file_offset, len)
        .map_err(|_| LoadError::TooLarge)?;
    map_stack(&mut memory)?;
    memory
        .write(file_offset, bytes)
        .expect("the code's pages were just mapped");
    let stack_pointer = STACK_TOP - 8;
    memory
        .write_uint(stack_pointer, 8, RETURN_ADDRESS)
        .expect("the stack was just mapped");
    let heap_start = page_end(file_offset.saturating_add(len));
    let mut cpu = Cpu::new(memory, Linux::new(heap_start), file_offset, stack_pointer);
    cpu.return_to(RETURN_ADDRESS);
    Ok(cpu)
}

fn map_stack(memory: &mut Memory) -> Result<(), LoadError> {
    memory
        .map(STACK_TOP - STACK_BYTES, STACK_BYTES)
        .map_err(|_| LoadError::TooLarge)
}

#[cfg(test)]
mod tests;
