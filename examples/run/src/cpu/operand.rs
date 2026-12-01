//! An instruction's operands, read and written: registers, memory and immediates; and the stack.

use iced_x86::{Instruction, OpKind, Register};

use super::{Cpu, Gpr, Trap};
use crate::stop::{Access, Fault};

impl Cpu {
    /// How many bytes operand `op` is.
    pub(super) fn width(instruction: &Instruction, op: u32) -> usize {
        match instruction.op_kind(op) {
            OpKind::Register => instruction.op_register(op).size(),
            OpKind::Memory
            | OpKind::MemorySegRSI
            | OpKind::MemorySegESI
            | OpKind::MemoryESRDI
            | OpKind::MemoryESEDI => instruction.memory_size().size(),
            _ => 8,
        }
    }

    /// The address memory operand `op` names.
    pub(super) fn address(&self, instruction: &Instruction, op: u32) -> Result<u64, Trap> {
        instruction
            .virtual_address(op, 0, |register, _, _| self.address_part(register))
            .ok_or(Trap::Unsupported)
    }

    fn address_part(&self, register: Register) -> Option<u64> {
        match register {
            Register::ES | Register::CS | Register::SS | Register::DS => Some(0),
            Register::FS => Some(self.fs_base),
            _ => self.reg(register).ok(),
        }
    }

    pub(super) fn read(&self, instruction: &Instruction, op: u32) -> Result<u64, Trap> {
        match instruction.op_kind(op) {
            OpKind::Register => self.reg(instruction.op_register(op)),
            OpKind::Memory => {
                let address = self.address(instruction, op)?;
                self.load(address, instruction.memory_size().size())
            }
            OpKind::Immediate8
            | OpKind::Immediate16
            | OpKind::Immediate32
            | OpKind::Immediate64
            | OpKind::Immediate8to16
            | OpKind::Immediate8to32
            | OpKind::Immediate8to64
            | OpKind::Immediate32to64 => Ok(instruction.immediate(op)),
            _ => Err(Trap::Unsupported),
        }
    }

    pub(super) fn write(
        &mut self,
        instruction: &Instruction,
        op: u32,
        value: u64,
    ) -> Result<(), Trap> {
        match instruction.op_kind(op) {
            OpKind::Register => self.set_reg(instruction.op_register(op), value),
            OpKind::Memory => {
                let address = self.address(instruction, op)?;
                self.store(address, instruction.memory_size().size(), value)
            }
            _ => Err(Trap::Unsupported),
        }
    }

    pub(super) fn load(&self, address: u64, width: usize) -> Result<u64, Trap> {
        self.memory.read_uint(address, width).map_err(|unmapped| {
            Trap::Fault(Fault::Unmapped {
                access: Access::Read,
                address: unmapped.address,
            })
        })
    }

    pub(super) fn store(&mut self, address: u64, width: usize, value: u64) -> Result<(), Trap> {
        self.memory
            .write_uint(address, width, value)
            .map_err(|unmapped| {
                Trap::Fault(Fault::Unmapped {
                    access: Access::Write,
                    address: unmapped.address,
                })
            })
    }

    pub(super) fn push(&mut self, value: u64, width: usize) -> Result<(), Trap> {
        let top = self.get(Gpr::Rsp).wrapping_sub(width as u64);
        self.store(top, width, value)?;
        self.set(Gpr::Rsp, top);
        Ok(())
    }

    pub(super) fn pop(&mut self, width: usize) -> Result<u64, Trap> {
        let top = self.get(Gpr::Rsp);
        let value = self.load(top, width)?;
        self.set(Gpr::Rsp, top.wrapping_add(width as u64));
        Ok(value)
    }
}
