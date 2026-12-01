use super::{Flags, mask, signed};
use iced_x86::ConditionCode;

#[test]
fn add_carries_and_overflows_at_each_width() {
    let mut flags = Flags::default();
    assert_eq!(flags.add(0xFF, 1, false, 1), 0);
    assert!(flags.carry && flags.zero && !flags.overflow);
    assert_eq!(flags.add(0x7F, 1, false, 1), 0x80);
    assert!(!flags.carry && flags.overflow && flags.sign);
    assert_eq!(flags.add(u64::MAX, 1, false, 8), 0);
    assert!(flags.carry && flags.zero);
    assert_eq!(flags.add(0xFFFF_FFFF, 0, true, 4), 0);
    assert!(flags.carry);
}

#[test]
fn sub_borrows_and_overflows_at_each_width() {
    let mut flags = Flags::default();
    assert_eq!(flags.sub(0, 1, false, 2), 0xFFFF);
    assert!(flags.carry && flags.sign && !flags.overflow);
    assert_eq!(flags.sub(0x8000_0000, 1, false, 4), 0x7FFF_FFFF);
    assert!(!flags.carry && flags.overflow);
    assert_eq!(flags.sub(5, 5, false, 8), 0);
    assert!(flags.zero && !flags.carry);
    assert_eq!(flags.sub(5, 5, true, 8), u64::MAX);
    assert!(flags.carry);
}

#[test]
fn compares_read_as_signed_and_unsigned() {
    let mut flags = Flags::default();
    flags.sub(1, u64::MAX, false, 8);
    assert_eq!(flags.holds(ConditionCode::g), Some(true));
    assert_eq!(flags.holds(ConditionCode::b), Some(true));
    assert_eq!(flags.holds(ConditionCode::a), Some(false));
    flags.sub(3, 3, false, 4);
    assert_eq!(flags.holds(ConditionCode::le), Some(true));
    assert_eq!(flags.holds(ConditionCode::ae), Some(true));
    assert_eq!(flags.holds(ConditionCode::None), None);
}

#[test]
fn inc_and_dec_leave_carry_alone() {
    let mut flags = Flags {
        carry: true,
        ..Flags::default()
    };
    assert_eq!(flags.inc(0xFF, 1), 0);
    assert!(flags.carry && flags.zero);
    flags.carry = false;
    assert_eq!(flags.dec(0, 4), 0xFFFF_FFFF);
    assert!(!flags.carry && flags.sign);
}

#[test]
fn logic_clears_carry_and_overflow() {
    let mut flags = Flags {
        carry: true,
        overflow: true,
        ..Flags::default()
    };
    assert_eq!(flags.logic(0x1_0000_0000, 4), 0);
    assert!(!flags.carry && !flags.overflow && flags.zero && flags.parity);
}

#[test]
fn shifts_put_the_last_bit_out_in_carry() {
    let mut flags = Flags::default();
    assert_eq!(flags.shl(0x81, 1, 1), 0x02);
    assert!(flags.carry && flags.overflow);
    assert_eq!(flags.shr(0x03, 1, 1), 0x01);
    assert!(flags.carry);
    assert_eq!(flags.sar(0x80, 7, 1), 0xFF);
    assert!(!flags.carry);
    assert_eq!(flags.sar(u64::MAX, 63, 8), u64::MAX);
    assert_eq!(flags.shl(1, 63, 8), 1 << 63);
    flags.zero = true;
    assert_eq!(flags.shl(0, 0, 8), 0);
    assert!(flags.zero);
}

#[test]
fn rotates_wrap_around() {
    let mut flags = Flags::default();
    assert_eq!(flags.rol(0x81, 1, 1), 0x03);
    assert!(flags.carry);
    assert_eq!(flags.ror(0x01, 1, 2), 0x8000);
    assert!(flags.carry);
    assert_eq!(flags.rol(0x1234, 16, 2), 0x1234);
}

#[test]
fn rflags_keeps_its_reserved_bit() {
    assert_eq!(Flags::default().rflags(), 0b10);
    let flags = Flags {
        carry: true,
        zero: true,
        ..Flags::default()
    };
    assert_eq!(flags.rflags(), 0b100_0011);
}

#[test]
fn widths_mask_and_sign_extend() {
    assert_eq!(mask(1), 0xFF);
    assert_eq!(mask(8), u64::MAX);
    assert_eq!(signed(0xFF, 1), -1);
    assert_eq!(signed(0x7FFF, 2), 0x7FFF);
    assert_eq!(signed(0x8000_0000, 4), -0x8000_0000);
}
