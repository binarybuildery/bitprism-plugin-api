//! What each supported instruction does: moves, integer arithmetic, shifts, the stack, jumps and
//! calls, conditional sets and moves, string stores and copies, and `syscall`. Anything else
//! stops the run as unsupported.

use iced_x86::{Instruction, Mnemonic, OpKind};

use super::flags::{mask, signed};
use super::{Cpu, Gpr, Trap};
use crate::linux;
use crate::stop::Fault;

impl Cpu {
    /// Runs `instruction`, a repeated one for up to `budget` rounds.
    pub(super) fn execute(&mut self, instruction: &Instruction, budget: u64) -> Result<(), Trap> {
        let width = Self::width(instruction, 0);
        match instruction.mnemonic() {
            Mnemonic::Nop
            | Mnemonic::Endbr64
            | Mnemonic::Pause
            | Mnemonic::Lfence
            | Mnemonic::Mfence
            | Mnemonic::Sfence
            | Mnemonic::Prefetcht0
            | Mnemonic::Prefetcht1
            | Mnemonic::Prefetcht2
            | Mnemonic::Prefetchnta
            | Mnemonic::Cld => {}
            Mnemonic::Mov | Mnemonic::Movzx => {
                let value = self.read(instruction, 1)?;
                self.write(instruction, 0, value)?;
            }
            Mnemonic::Movsx | Mnemonic::Movsxd => {
                let value = signed(self.read(instruction, 1)?, Self::width(instruction, 1));
                self.write(instruction, 0, value as u64)?;
            }
            Mnemonic::Lea => {
                let address = self.address(instruction, 1)?;
                self.write(instruction, 0, address)?;
            }
            Mnemonic::Xchg => {
                let (a, b) = (self.read(instruction, 0)?, self.read(instruction, 1)?);
                self.write(instruction, 0, b)?;
                self.write(instruction, 1, a)?;
            }
            Mnemonic::Add
            | Mnemonic::Adc
            | Mnemonic::Sub
            | Mnemonic::Sbb
            | Mnemonic::Cmp
            | Mnemonic::And
            | Mnemonic::Or
            | Mnemonic::Xor
            | Mnemonic::Test => self.binary(instruction, width)?,
            Mnemonic::Inc | Mnemonic::Dec | Mnemonic::Neg | Mnemonic::Not => {
                self.unary(instruction, width)?;
            }
            Mnemonic::Shl
            | Mnemonic::Sal
            | Mnemonic::Shr
            | Mnemonic::Sar
            | Mnemonic::Rol
            | Mnemonic::Ror => self.shift(instruction, width)?,
            Mnemonic::Imul if instruction.op_count() > 1 => self.imul(instruction, width)?,
            Mnemonic::Mul | Mnemonic::Imul => self.widening_multiply(instruction, width)?,
            Mnemonic::Div | Mnemonic::Idiv => self.divide(instruction, width)?,
            Mnemonic::Cbw => self.sign_extend_rax(1),
            Mnemonic::Cwde => self.sign_extend_rax(2),
            Mnemonic::Cdqe => self.sign_extend_rax(4),
            Mnemonic::Cwd => self.sign_into_rdx(2),
            Mnemonic::Cdq => self.sign_into_rdx(4),
            Mnemonic::Cqo => self.sign_into_rdx(8),
            Mnemonic::Push => {
                let value = self.read(instruction, 0)?;
                let width = match instruction.op_kind(0) {
                    OpKind::Register | OpKind::Memory => width,
                    _ => 8,
                };
                self.push(value, width)?;
            }
            Mnemonic::Pop => {
                let value = self.pop(width)?;
                self.write(instruction, 0, value)?;
            }
            Mnemonic::Leave => {
                self.set(Gpr::Rsp, self.get(Gpr::Rbp));
                let rbp = self.pop(8)?;
                self.set(Gpr::Rbp, rbp);
            }
            Mnemonic::Call => {
                let target = self.branch_target(instruction)?;
                self.push(self.rip, 8)?;
                self.rip = target;
            }
            Mnemonic::Ret => {
                self.rip = self.pop(8)?;
                if instruction.op_count() == 1 {
                    let freed = self.read(instruction, 0)?;
                    self.set(Gpr::Rsp, self.get(Gpr::Rsp).wrapping_add(freed));
                }
            }
            Mnemonic::Jmp => self.rip = self.branch_target(instruction)?,
            Mnemonic::Loop => {
                let count = self.get(Gpr::Rcx).wrapping_sub(1);
                self.set(Gpr::Rcx, count);
                if count != 0 {
                    self.rip = self.branch_target(instruction)?;
                }
            }
            Mnemonic::Jrcxz => {
                if self.get(Gpr::Rcx) == 0 {
                    self.rip = self.branch_target(instruction)?;
                }
            }
            Mnemonic::Stosb | Mnemonic::Stosw | Mnemonic::Stosd | Mnemonic::Stosq
                if instruction.code().is_string_instruction() =>
            {
                self.store_string(instruction, width, budget)?;
            }
            Mnemonic::Movsb | Mnemonic::Movsw | Mnemonic::Movsd | Mnemonic::Movsq
                if instruction.code().is_string_instruction() =>
            {
                self.copy_string(instruction, width, budget)?;
            }
            Mnemonic::Syscall => linux::syscall(self)?,
            Mnemonic::Int3 => return Err(Fault::Breakpoint.into()),
            Mnemonic::Hlt => return Err(Fault::Halt.into()),
            mnemonic => self.conditional(instruction, mnemonic)?,
        }
        Ok(())
    }

    /// Runs `jcc`, `setcc` and `cmovcc`.
    fn conditional(&mut self, instruction: &Instruction, mnemonic: Mnemonic) -> Result<(), Trap> {
        let holds = self
            .flags
            .holds(instruction.condition_code())
            .ok_or(Trap::Unsupported)?;
        if instruction.is_jcc_short_or_near() {
            if holds {
                self.rip = self.branch_target(instruction)?;
            }
        } else if is_setcc(mnemonic) {
            self.write(instruction, 0, u64::from(holds))?;
        } else if is_cmovcc(mnemonic) {
            let value = if holds {
                self.read(instruction, 1)?
            } else {
                self.read(instruction, 0)?
            };
            self.write(instruction, 0, value)?;
        } else {
            return Err(Trap::Unsupported);
        }
        Ok(())
    }

    fn branch_target(&self, instruction: &Instruction) -> Result<u64, Trap> {
        match instruction.op_kind(0) {
            OpKind::NearBranch64 => Ok(instruction.near_branch_target()),
            OpKind::Register | OpKind::Memory => self.read(instruction, 0),
            _ => Err(Trap::Unsupported),
        }
    }

    fn binary(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let a = self.read(instruction, 0)?;
        let b = self.read(instruction, 1)?;
        let carry = self.flags.carry;
        let flags = &mut self.flags;
        let result = match instruction.mnemonic() {
            Mnemonic::Add => flags.add(a, b, false, width),
            Mnemonic::Adc => flags.add(a, b, carry, width),
            Mnemonic::Sub | Mnemonic::Cmp => flags.sub(a, b, false, width),
            Mnemonic::Sbb => flags.sub(a, b, carry, width),
            Mnemonic::And | Mnemonic::Test => flags.logic(a & b, width),
            Mnemonic::Or => flags.logic(a | b, width),
            _ => flags.logic(a ^ b, width),
        };
        if matches!(instruction.mnemonic(), Mnemonic::Cmp | Mnemonic::Test) {
            return Ok(());
        }
        self.write(instruction, 0, result)
    }

    fn unary(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let a = self.read(instruction, 0)?;
        let result = match instruction.mnemonic() {
            Mnemonic::Inc => self.flags.inc(a, width),
            Mnemonic::Dec => self.flags.dec(a, width),
            Mnemonic::Neg => self.flags.sub(0, a, false, width),
            _ => !a & mask(width),
        };
        self.write(instruction, 0, result)
    }

    fn shift(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let a = self.read(instruction, 0)?;
        let count_mask = if width == 8 { 0x3F } else { 0x1F };
        let count = if instruction.op_count() > 1 {
            self.read(instruction, 1)?
        } else {
            1
        };
        let count = (count & count_mask) as u32;
        let flags = &mut self.flags;
        let result = match instruction.mnemonic() {
            Mnemonic::Shl | Mnemonic::Sal => flags.shl(a, count, width),
            Mnemonic::Shr => flags.shr(a, count, width),
            Mnemonic::Sar => flags.sar(a, count, width),
            Mnemonic::Rol => flags.rol(a, count, width),
            _ => flags.ror(a, count, width),
        };
        self.write(instruction, 0, result)
    }

    /// `imul` with two or three operands: the product cut to the destination.
    fn imul(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let (a, b) = if instruction.op_count() == 3 {
            (self.read(instruction, 1)?, self.read(instruction, 2)?)
        } else {
            (self.read(instruction, 0)?, self.read(instruction, 1)?)
        };
        let product = i128::from(signed(a, width)) * i128::from(signed(b, width));
        let result = product as u64 & mask(width);
        self.flags
            .multiplied(i128::from(signed(result, width)) != product);
        self.write(instruction, 0, result)
    }

    /// One-operand `mul` and `imul`: `rdx:rax` (or `ax`) takes the whole product.
    fn widening_multiply(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let a = self.get(Gpr::Rax) & mask(width);
        let b = self.read(instruction, 0)?;
        let bits = width as u32 * 8;
        let (low, high, overflowed) = if instruction.mnemonic() == Mnemonic::Mul {
            let product = u128::from(a) * u128::from(b);
            let high = (product >> bits) as u64 & mask(width);
            (product as u64 & mask(width), high, high != 0)
        } else {
            let product = i128::from(signed(a, width)) * i128::from(signed(b, width));
            let low = product as u64 & mask(width);
            let high = (product >> bits) as u64 & mask(width);
            (low, high, i128::from(signed(low, width)) != product)
        };
        self.flags.multiplied(overflowed);
        self.set_halves(width, low, high);
        Ok(())
    }

    /// `div` and `idiv`: `rdx:rax` (or `ax`) divided, the quotient in `rax`, the rest in `rdx`.
    fn divide(&mut self, instruction: &Instruction, width: usize) -> Result<(), Trap> {
        let divisor = self.read(instruction, 0)?;
        let bits = width as u32 * 8;
        let (low, high) = if width == 1 {
            let ax = self.get(Gpr::Rax);
            (ax & 0xFF, ax >> 8 & 0xFF)
        } else {
            (
                self.get(Gpr::Rax) & mask(width),
                self.get(Gpr::Rdx) & mask(width),
            )
        };
        let dividend = u128::from(high) << bits | u128::from(low);
        let divide_error = Trap::Fault(Fault::DivideError);
        let (quotient, remainder) = if instruction.mnemonic() == Mnemonic::Div {
            let divisor = u128::from(divisor);
            let quotient = dividend.checked_div(divisor).ok_or(divide_error)?;
            if quotient > u128::from(mask(width)) {
                return Err(Trap::Fault(Fault::DivideError));
            }
            (quotient as u64, (dividend % divisor) as u64)
        } else {
            let unused = 128 - 2 * bits;
            let dividend = ((dividend << unused) as i128) >> unused;
            let divisor = i128::from(signed(divisor, width));
            let quotient = dividend.checked_div(divisor).ok_or(divide_error)?;
            let limit = 1_i128 << (bits - 1);
            if quotient < -limit || quotient >= limit {
                return Err(Trap::Fault(Fault::DivideError));
            }
            (quotient as u64, (dividend % divisor) as u64)
        };
        self.set_halves(width, quotient & mask(width), remainder & mask(width));
        Ok(())
    }

    /// `low` into `al`/`ax`/`eax`/`rax` and `high` into `ah`/`dx`/`edx`/`rdx`, as a widening
    /// multiply or a divide leaves them.
    fn set_halves(&mut self, width: usize, low: u64, high: u64) {
        if width == 1 {
            let rax = self.get(Gpr::Rax) & !0xFFFF;
            self.set(Gpr::Rax, rax | high << 8 | low);
            return;
        }
        let keep = |old: u64| if width == 2 { old & !0xFFFF } else { 0 };
        self.set(Gpr::Rax, keep(self.get(Gpr::Rax)) | low);
        self.set(Gpr::Rdx, keep(self.get(Gpr::Rdx)) | high);
    }

    /// `cbw`, `cwde` and `cdqe`: the low `from` bytes of `rax` sign-extended to twice as many.
    fn sign_extend_rax(&mut self, from: usize) {
        let to = from * 2;
        let extended = signed(self.get(Gpr::Rax), from) as u64 & mask(to);
        let kept = if to == 2 {
            self.get(Gpr::Rax) & !0xFFFF
        } else {
            0
        };
        self.set(Gpr::Rax, kept | extended);
    }

    /// `cwd`, `cdq` and `cqo`: `rdx` (as wide as `width`) filled with the sign of `rax`.
    fn sign_into_rdx(&mut self, width: usize) {
        let sign = if signed(self.get(Gpr::Rax), width) < 0 {
            mask(width)
        } else {
            0
        };
        let kept = if width == 2 {
            self.get(Gpr::Rdx) & !0xFFFF
        } else {
            0
        };
        self.set(Gpr::Rdx, kept | sign);
    }

    /// `stos`: `rax` stored at `rdi`, `rcx` times with `rep`.
    fn store_string(
        &mut self,
        instruction: &Instruction,
        width: usize,
        budget: u64,
    ) -> Result<(), Trap> {
        let value = self.get(Gpr::Rax);
        self.repeat(instruction, budget, |cpu| {
            let rdi = cpu.get(Gpr::Rdi);
            cpu.store(rdi, width, value)?;
            cpu.set(Gpr::Rdi, rdi.wrapping_add(width as u64));
            Ok(())
        })
    }

    /// `movs`: from `rsi` to `rdi`, `rcx` times with `rep`.
    fn copy_string(
        &mut self,
        instruction: &Instruction,
        width: usize,
        budget: u64,
    ) -> Result<(), Trap> {
        self.repeat(instruction, budget, |cpu| {
            let (rsi, rdi) = (cpu.get(Gpr::Rsi), cpu.get(Gpr::Rdi));
            let value = cpu.load(rsi, width)?;
            cpu.store(rdi, width, value)?;
            cpu.set(Gpr::Rsi, rsi.wrapping_add(width as u64));
            cpu.set(Gpr::Rdi, rdi.wrapping_add(width as u64));
            Ok(())
        })
    }

    /// Runs `once`, or with `rep` until `rcx` is zero, each round a step, at most `budget` of
    /// them: the instruction runs on in the next step while any are left, so a long repeat
    /// counts against the step limit. A fault leaves `rcx` at the round that faulted.
    fn repeat(
        &mut self,
        instruction: &Instruction,
        budget: u64,
        mut once: impl FnMut(&mut Self) -> Result<(), Trap>,
    ) -> Result<(), Trap> {
        if !instruction.has_rep_prefix() {
            return once(self);
        }
        let mut left = self.get(Gpr::Rcx);
        if left == 0 {
            self.steps += 1;
            return Ok(());
        }
        for _ in 0..budget.max(1) {
            once(self)?;
            left -= 1;
            self.set(Gpr::Rcx, left);
            self.steps += 1;
            if left == 0 {
                return Ok(());
            }
        }
        self.rip = instruction.ip();
        Ok(())
    }
}

const fn is_setcc(mnemonic: Mnemonic) -> bool {
    matches!(
        mnemonic,
        Mnemonic::Seto
            | Mnemonic::Setno
            | Mnemonic::Setb
            | Mnemonic::Setae
            | Mnemonic::Sete
            | Mnemonic::Setne
            | Mnemonic::Setbe
            | Mnemonic::Seta
            | Mnemonic::Sets
            | Mnemonic::Setns
            | Mnemonic::Setp
            | Mnemonic::Setnp
            | Mnemonic::Setl
            | Mnemonic::Setge
            | Mnemonic::Setle
            | Mnemonic::Setg
    )
}

const fn is_cmovcc(mnemonic: Mnemonic) -> bool {
    matches!(
        mnemonic,
        Mnemonic::Cmovo
            | Mnemonic::Cmovno
            | Mnemonic::Cmovb
            | Mnemonic::Cmovae
            | Mnemonic::Cmove
            | Mnemonic::Cmovne
            | Mnemonic::Cmovbe
            | Mnemonic::Cmova
            | Mnemonic::Cmovs
            | Mnemonic::Cmovns
            | Mnemonic::Cmovp
            | Mnemonic::Cmovnp
            | Mnemonic::Cmovl
            | Mnemonic::Cmovge
            | Mnemonic::Cmovle
            | Mnemonic::Cmovg
    )
}
