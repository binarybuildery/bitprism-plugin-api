//! The few Linux system calls a small program needs: `read` (always at the end of input),
//! `write`, `writev`, `brk`, `arch_prctl` and `exit`. Any other stops the run.

use crate::cpu::{Cpu, Gpr, Trap};
use crate::output::{Output, Stream};
use crate::stop::Fault;

const READ: u64 = 0;
const WRITE: u64 = 1;
const WRITEV: u64 = 20;
const BRK: u64 = 12;
const EXIT: u64 = 60;
const ARCH_PRCTL: u64 = 158;
const EXIT_GROUP: u64 = 231;

const EBADF: i64 = 9;
const EFAULT: i64 = 14;
const EINVAL: i64 = 22;

const ARCH_SET_FS: u64 = 0x1002;
const ARCH_GET_FS: u64 = 0x1003;

/// Most bytes one `write` takes; it reports writing only these, as a pipe may.
const MAX_WRITE: u64 = 1 << 20;

/// Most buffers one `writev` takes, as Linux's `IOV_MAX`.
const MAX_IOVECS: u64 = 1024;

/// What the system keeps for a program besides its memory.
pub struct Linux {
    pub output: Output,
    /// The end of the heap `brk` grows, first just past the program.
    brk: u64,
}

impl Linux {
    pub fn new(heap_start: u64) -> Self {
        Self {
            output: Output::default(),
            brk: heap_start,
        }
    }
}

/// Runs the system call `rax` names, with its arguments in `rdi`, `rsi`, `rdx` and `r10`.
pub fn syscall(cpu: &mut Cpu) -> Result<(), Trap> {
    let number = cpu.get(Gpr::Rax);
    let [a, b, c] = [Gpr::Rdi, Gpr::Rsi, Gpr::Rdx].map(|gpr| cpu.get(gpr));
    let result = match number {
        READ => read(a),
        WRITE => write(cpu, a, b, c),
        WRITEV => writev(cpu, a, b, c),
        BRK => brk(cpu, a),
        ARCH_PRCTL => arch_prctl(cpu, a, b),
        EXIT | EXIT_GROUP => return Err(Trap::Exit((a & 0xFF) as i32)),
        _ => return Err(Fault::UnknownSyscall(number).into()),
    };
    cpu.set(Gpr::Rcx, cpu.rip);
    cpu.set(Gpr::R11, cpu.flags.rflags());
    cpu.set(Gpr::Rax, result as u64);
    Ok(())
}

/// Standard input is empty; there is no other file.
const fn read(fd: u64) -> i64 {
    if fd == 0 { 0 } else { -EBADF }
}

fn stream_of(fd: u64) -> Option<Stream> {
    match fd {
        1 => Some(Stream::Out),
        2 => Some(Stream::Err),
        _ => None,
    }
}

/// Writes `len` bytes from `buffer`, reading only those the output still keeps.
fn write(cpu: &mut Cpu, fd: u64, buffer: u64, len: u64) -> i64 {
    let Some(stream) = stream_of(fd) else {
        return -EBADF;
    };
    let accepted = len.min(MAX_WRITE);
    let kept = accepted.min(cpu.linux.output.room() as u64);
    let mut bytes = vec![0; kept as usize];
    if cpu.memory.read(buffer, &mut bytes).is_err() {
        return -EFAULT;
    }
    cpu.linux.output.write(stream, &bytes);
    if kept < accepted {
        cpu.linux.output.truncated = true;
    }
    accepted as i64
}

fn writev(cpu: &mut Cpu, fd: u64, vectors: u64, count: u64) -> i64 {
    if stream_of(fd).is_none() {
        return -EBADF;
    }
    if count > MAX_IOVECS {
        return -EINVAL;
    }
    let mut written = 0;
    for index in 0..count {
        let at = vectors.wrapping_add(index * 16);
        let (Ok(buffer), Ok(len)) = (
            cpu.memory.read_uint(at, 8),
            cpu.memory.read_uint(at.wrapping_add(8), 8),
        ) else {
            return -EFAULT;
        };
        let wrote = write(cpu, fd, buffer, len);
        if wrote < 0 {
            return wrote;
        }
        written += wrote;
    }
    written
}

/// Moves the end of the heap to `end`, mapping what it grows by; answers where the end is.
fn brk(cpu: &mut Cpu, end: u64) -> i64 {
    let current = cpu.linux.brk;
    if end > current && cpu.memory.map(current, end - current).is_ok() {
        cpu.linux.brk = end;
    }
    cpu.linux.brk as i64
}

fn arch_prctl(cpu: &mut Cpu, code: u64, address: u64) -> i64 {
    match code {
        ARCH_SET_FS => {
            cpu.fs_base = address;
            0
        }
        ARCH_GET_FS => match cpu.memory.write_uint(address, 8, cpu.fs_base) {
            Ok(()) => 0,
            Err(_) => -EFAULT,
        },
        _ => -EINVAL,
    }
}

#[cfg(test)]
mod tests;
