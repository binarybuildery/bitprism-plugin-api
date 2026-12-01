//! An x86-64 CPU running user code one instruction at a time: the general registers, the status
//! flags and an address space. iced-x86 decodes; [`execute`] runs what it decoded.

mod execute;
mod flags;
mod operand;

use iced_x86::{
    Decoder, DecoderError, DecoderOptions, Formatter, Instruction, IntelFormatter, Register,
};

use crate::linux::Linux;
use crate::memory::Memory;
use crate::stop::{Access, Fault, Stop};

pub use flags::Flags;

/// The longest an x86 instruction can be.
const MAX_INSTRUCTION_BYTES: usize = 15;

pub struct Cpu {
    gpr: [u64; 16],
    pub rip: u64,
    pub flags: Flags,
    pub fs_base: u64,
    pub memory: Memory,
    pub linux: Linux,
    /// Reaching this address returns from the code to whoever called it.
    return_address: Option<u64>,
    /// Instructions run so far, each round of a repeated one counted.
    pub steps: u64,
}

/// A repeated string instruction, which counts its rounds as it runs them.
fn counts_its_rounds(instruction: &Instruction) -> bool {
    instruction.has_rep_prefix() && instruction.code().is_string_instruction()
}

/// Why an instruction did not finish.
pub enum Trap {
    Fault(Fault),
    /// The instruction, or an operand of it, is one this interpreter does not run.
    Unsupported,
    Exit(i32),
}

impl From<Fault> for Trap {
    fn from(fault: Fault) -> Self {
        Self::Fault(fault)
    }
}

/// A general register named outside an instruction's operands, numbered as its encoding numbers
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpr {
    Rax = 0,
    Rcx = 1,
    Rdx = 2,
    Rsp = 4,
    Rbp = 5,
    Rsi = 6,
    Rdi = 7,
    R11 = 11,
}

impl Cpu {
    pub fn new(memory: Memory, linux: Linux, entry: u64, stack_pointer: u64) -> Self {
        let mut cpu = Self {
            gpr: [0; 16],
            rip: entry,
            flags: Flags::default(),
            fs_base: 0,
            memory,
            linux,
            return_address: None,
            steps: 0,
        };
        cpu.set(Gpr::Rsp, stack_pointer);
        cpu
    }

    /// Returning to `address` ends the run, as the return of code called as a function.
    pub const fn return_to(&mut self, address: u64) {
        self.return_address = Some(address);
    }

    pub const fn get(&self, gpr: Gpr) -> u64 {
        self.gpr[gpr as usize]
    }

    pub const fn set(&mut self, gpr: Gpr, value: u64) {
        self.gpr[gpr as usize] = value;
    }

    /// The value of `register`, a general register of any width.
    fn reg(&self, register: Register) -> Result<u64, Trap> {
        if let Some(slot) = high_byte_slot(register) {
            return Ok(self.gpr[slot] >> 8 & 0xFF);
        }
        let slot = gpr_slot(register).ok_or(Trap::Unsupported)?;
        Ok(self.gpr[slot] & flags::mask(register.size()))
    }

    /// Writes `value` to `register` as the CPU does: a 32-bit write clears the upper half, an
    /// 8- or 16-bit one keeps the rest.
    fn set_reg(&mut self, register: Register, value: u64) -> Result<(), Trap> {
        if let Some(slot) = high_byte_slot(register) {
            self.gpr[slot] = self.gpr[slot] & !0xFF00 | (value & 0xFF) << 8;
            return Ok(());
        }
        let slot = gpr_slot(register).ok_or(Trap::Unsupported)?;
        let width = register.size();
        let kept = if width >= 4 {
            0
        } else {
            self.gpr[slot] & !flags::mask(width)
        };
        self.gpr[slot] = kept | value & flags::mask(width);
        Ok(())
    }

    /// Runs one instruction, or up to `budget` rounds of a repeated one, counting them in
    /// [`Self::steps`].
    pub fn step(&mut self, budget: u64) -> Result<(), Stop> {
        if self.return_address == Some(self.rip) {
            return Err(Stop::Returned(self.get(Gpr::Rax)));
        }
        let instruction = self.decode()?;
        self.rip = instruction.next_ip();
        self.execute(&instruction, budget)
            .map_err(|trap| stop_of(trap, &instruction))?;
        if !counts_its_rounds(&instruction) {
            self.steps += 1;
        }
        Ok(())
    }

    fn decode(&self) -> Result<Instruction, Stop> {
        let mut bytes = [0; MAX_INSTRUCTION_BYTES];
        let fetched = self.memory.fetch(self.rip, &mut bytes);
        let fault = |fault| Stop::Fault {
            rip: self.rip,
            fault,
        };
        let unmapped = |address| {
            fault(Fault::Unmapped {
                access: Access::Fetch,
                address,
            })
        };
        if fetched == 0 {
            return Err(unmapped(self.rip));
        }
        let mut decoder = Decoder::with_ip(64, &bytes[..fetched], self.rip, DecoderOptions::NONE);
        let instruction = decoder.decode();
        if instruction.is_invalid() {
            return Err(if decoder.last_error() == DecoderError::NoMoreBytes {
                unmapped(self.rip.wrapping_add(fetched as u64))
            } else {
                fault(Fault::Undecodable)
            });
        }
        Ok(instruction)
    }
}

fn stop_of(trap: Trap, instruction: &Instruction) -> Stop {
    let fault = match trap {
        Trap::Exit(code) => return Stop::Exited(code),
        Trap::Fault(fault) => fault,
        Trap::Unsupported => {
            let mut text = String::new();
            IntelFormatter::new().format(instruction, &mut text);
            Fault::Unsupported(text)
        }
    };
    Stop::Fault {
        rip: instruction.ip(),
        fault,
    }
}

/// Where `register`, a general register of any width but a high byte, lives.
fn gpr_slot(register: Register) -> Option<usize> {
    let full = register.full_register();
    full.is_gpr64().then(|| full.number())
}

/// Where `ah`, `ch`, `dh` or `bh` lives: bits 8 to 15 of `rax`, `rcx`, `rdx` or `rbx`.
const fn high_byte_slot(register: Register) -> Option<usize> {
    match register {
        Register::AH => Some(0),
        Register::CH => Some(1),
        Register::DH => Some(2),
        Register::BH => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
