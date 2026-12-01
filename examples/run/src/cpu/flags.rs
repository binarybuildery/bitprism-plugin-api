//! The status flags, and the arithmetic that sets them. Values are `width` bytes wide (1, 2, 4
//! or 8), kept in the low bits of a `u64`.

use iced_x86::ConditionCode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub carry: bool,
    pub parity: bool,
    pub zero: bool,
    pub sign: bool,
    pub overflow: bool,
}

/// The bits a `width`-byte value uses.
pub const fn mask(width: usize) -> u64 {
    if width >= 8 {
        u64::MAX
    } else {
        (1 << (width * 8)) - 1
    }
}

const fn sign_bit(width: usize) -> u64 {
    1 << (width * 8 - 1)
}

/// `value`, a `width`-byte two's complement number.
pub const fn signed(value: u64, width: usize) -> i64 {
    let unused = 64 - width as u32 * 8;
    ((value << unused) as i64) >> unused
}

impl Flags {
    /// Whether `condition` holds, as `jcc`, `setcc` and `cmovcc` read it; `None` for an
    /// instruction without one.
    pub const fn holds(self, condition: ConditionCode) -> Option<bool> {
        let less = self.sign != self.overflow;
        Some(match condition {
            ConditionCode::None => return None,
            ConditionCode::o => self.overflow,
            ConditionCode::no => !self.overflow,
            ConditionCode::b => self.carry,
            ConditionCode::ae => !self.carry,
            ConditionCode::e => self.zero,
            ConditionCode::ne => !self.zero,
            ConditionCode::be => self.carry || self.zero,
            ConditionCode::a => !self.carry && !self.zero,
            ConditionCode::s => self.sign,
            ConditionCode::ns => !self.sign,
            ConditionCode::p => self.parity,
            ConditionCode::np => !self.parity,
            ConditionCode::l => less,
            ConditionCode::ge => !less,
            ConditionCode::le => self.zero || less,
            ConditionCode::g => !self.zero && !less,
        })
    }

    /// The flags as `pushfq` and `syscall` save them.
    pub fn rflags(self) -> u64 {
        const ALWAYS_SET: u64 = 1 << 1;
        [
            (self.carry, 0),
            (self.parity, 2),
            (self.zero, 6),
            (self.sign, 7),
            (self.overflow, 11),
        ]
        .into_iter()
        .filter(|(set, _)| *set)
        .fold(ALWAYS_SET, |flags, (_, bit)| flags | 1 << bit)
    }

    /// Sets zero, sign and parity from `result`, and returns it cut to `width`.
    fn result(&mut self, result: u64, width: usize) -> u64 {
        let result = result & mask(width);
        self.zero = result == 0;
        self.sign = result & sign_bit(width) != 0;
        self.parity = (result as u8).count_ones().is_multiple_of(2);
        result
    }

    /// `a + b + carry`, as `add` and `adc` compute it.
    pub fn add(&mut self, a: u64, b: u64, carry: bool, width: usize) -> u64 {
        let (a, b) = (a & mask(width), b & mask(width));
        let sum = u128::from(a) + u128::from(b) + u128::from(carry);
        let result = self.result(sum as u64, width);
        self.carry = sum > u128::from(mask(width));
        self.overflow = (a ^ result) & (b ^ result) & sign_bit(width) != 0;
        result
    }

    /// `a - b - borrow`, as `sub`, `sbb` and `cmp` compute it.
    pub fn sub(&mut self, a: u64, b: u64, borrow: bool, width: usize) -> u64 {
        let (a, b) = (a & mask(width), b & mask(width));
        let result = self.result(a.wrapping_sub(b).wrapping_sub(u64::from(borrow)), width);
        self.carry = u128::from(a) < u128::from(b) + u128::from(borrow);
        self.overflow = (a ^ b) & (a ^ result) & sign_bit(width) != 0;
        result
    }

    /// The result of `and`, `or`, `xor` or `test`, which clear carry and overflow.
    pub fn logic(&mut self, result: u64, width: usize) -> u64 {
        self.carry = false;
        self.overflow = false;
        self.result(result, width)
    }

    /// `a + 1`, as `inc` computes it: carry is left alone.
    pub fn inc(&mut self, a: u64, width: usize) -> u64 {
        let carry = self.carry;
        let result = self.add(a, 1, false, width);
        self.carry = carry;
        result
    }

    /// `a - 1`, as `dec` computes it: carry is left alone.
    pub fn dec(&mut self, a: u64, width: usize) -> u64 {
        let carry = self.carry;
        let result = self.sub(a, 1, false, width);
        self.carry = carry;
        result
    }

    /// `a << count`; `count` already masked as the CPU masks it.
    pub fn shl(&mut self, a: u64, count: u32, width: usize) -> u64 {
        let a = a & mask(width);
        if count == 0 {
            return a;
        }
        let wide = u128::from(a) << count;
        let result = self.result(wide as u64, width);
        self.carry = (wide >> (width * 8)) & 1 == 1;
        self.overflow = (result & sign_bit(width) != 0) != self.carry;
        result
    }

    /// `a >> count`, filling with zeros.
    pub fn shr(&mut self, a: u64, count: u32, width: usize) -> u64 {
        let a = a & mask(width);
        if count == 0 {
            return a;
        }
        self.carry = a.checked_shr(count - 1).unwrap_or(0) & 1 == 1;
        self.overflow = a & sign_bit(width) != 0;
        self.result(a.checked_shr(count).unwrap_or(0), width)
    }

    /// `a >> count`, filling with the sign.
    pub fn sar(&mut self, a: u64, count: u32, width: usize) -> u64 {
        if count == 0 {
            return a & mask(width);
        }
        let value = signed(a, width);
        self.carry = (value >> (count - 1).min(63)) & 1 == 1;
        self.overflow = false;
        self.result((value >> count.min(63)) as u64, width)
    }

    /// `a` rotated left by `count`; only carry and overflow change.
    pub fn rol(&mut self, a: u64, count: u32, width: usize) -> u64 {
        let bits = width as u32 * 8;
        let a = a & mask(width);
        if count == 0 {
            return a;
        }
        let count = count % bits;
        let result = if count == 0 {
            a
        } else {
            ((a << count) | (a >> (bits - count))) & mask(width)
        };
        self.carry = result & 1 == 1;
        self.overflow = (result & sign_bit(width) != 0) != self.carry;
        result
    }

    /// `a` rotated right by `count`; only carry and overflow change.
    pub fn ror(&mut self, a: u64, count: u32, width: usize) -> u64 {
        let bits = width as u32 * 8;
        let a = a & mask(width);
        if count == 0 {
            return a;
        }
        let count = count % bits;
        let result = if count == 0 {
            a
        } else {
            ((a >> count) | (a << (bits - count))) & mask(width)
        };
        let top = result & sign_bit(width) != 0;
        self.carry = top;
        self.overflow = top != (result & (sign_bit(width) >> 1) != 0);
        result
    }

    /// Carry and overflow after a multiply: set when the full product does not fit its low half.
    pub const fn multiplied(&mut self, overflowed: bool) {
        self.carry = overflowed;
        self.overflow = overflowed;
    }
}

#[cfg(test)]
mod tests;
