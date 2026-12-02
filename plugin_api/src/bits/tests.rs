use super::*;

fn input(bits: &[u8], bit_count: u64, base_bit_addr: u64) -> RenderInput {
    RenderInput {
        bits: bits.to_vec(),
        bit_count,
        base_bit_addr,
        variant: None,
    }
}

#[test]
fn bits_count_from_the_least_significant() {
    let input = input(&[0b0000_0101], 3, 0);
    assert_eq!(input.bit(0), Some(true));
    assert_eq!(input.bit(1), Some(false));
    assert_eq!(input.bit(2), Some(true));
    assert_eq!(input.bit(3), None);
}

#[test]
fn read_bits_crosses_bytes_and_stays_inside() {
    let input = input(&[0xF0, 0x0F], 16, 0);
    assert_eq!(input.read_bits(4, 8), Some(0xFF));
    assert_eq!(input.read_bits(0, 16), Some(0x0FF0));
    assert_eq!(input.read_bits(9, 8), None);
    assert_eq!(input.read_bits(0, 65), None);
    assert_eq!(input.read_bits(16, 0), Some(0));
}

#[test]
fn whole_bytes_leave_out_a_partial_last_one() {
    assert_eq!(input(&[1, 2, 3], 20, 0).whole_bytes(), [1, 2]);
    assert_eq!(input(&[1, 2], 16, 0).whole_bytes(), [1, 2]);
    assert!(input(&[1], 7, 0).whole_bytes().is_empty());
}

#[test]
fn aligned_only_on_a_byte_boundary() {
    assert!(input(&[], 0, 16).byte_aligned());
    assert!(!input(&[], 0, 3).byte_aligned());
}

#[test]
fn read_bits_matches_reading_each_bit() {
    let bytes = [0xA5, 0x3C, 0xFF, 0x01, 0x80, 0x7E, 0x55, 0xC3, 0x99, 0x42];
    let input = input(&bytes, 77, 0);
    for start in 0..=77 {
        for count in 0..=64_u32 {
            let one_by_one = (0..u64::from(count)).try_fold(0_u64, |value, offset| {
                Some(value | (u64::from(input.bit(start + offset)?) << offset))
            });
            assert_eq!(input.read_bits(start, count), one_by_one, "{start} {count}");
        }
    }
}
