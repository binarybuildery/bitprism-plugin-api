use super::{LoadError, load};
use crate::run::run;
use crate::stop::Stop;
use crate::testing::{BASE, HELLO, SQUARES, TEST_STEP_LIMIT, printed, run_bytes};

#[test]
fn the_hello_executable_prints_and_exits() {
    let outcome = run_bytes(HELLO);
    assert_eq!(printed(&outcome), "Hello, world!\n");
    assert_eq!(outcome.stop, Stop::Exited(0));
    assert_eq!(outcome.steps, 8);
}

#[test]
fn the_c_program_prints_its_squares() {
    let outcome = run_bytes(SQUARES);
    assert_eq!(
        printed(&outcome),
        "Hello, world!\nsquares: 1 4 9 16 25 36 49 64 81 100\n"
    );
    assert_eq!(outcome.stop, Stop::Exited(0));
}

#[test]
fn plain_code_runs_where_it_lies_in_the_file() {
    let code = [0x48, 0x8D, 0x05, 0xF9, 0xFF, 0xFF, 0xFF, 0xC3];
    let outcome = run(load(&code, BASE).expect("loads"), TEST_STEP_LIMIT);
    assert_eq!(outcome.stop, Stop::Returned(BASE));
}

#[test]
fn a_dynamic_executable_is_refused() {
    let mut elf = HELLO.to_vec();
    let table = usize::from(elf[32]);
    elf[table..table + 4].copy_from_slice(&3_u32.to_le_bytes());
    assert_eq!(load(&elf, 0).err(), Some(LoadError::Dynamic));
}

#[test]
fn another_machine_is_refused() {
    let mut elf = HELLO.to_vec();
    elf[18] = 183;
    assert_eq!(load(&elf, 0).err(), Some(LoadError::NotX86_64(183)));
}

#[test]
fn a_cut_header_is_refused() {
    assert_eq!(load(&HELLO[..40], 0).err(), Some(LoadError::Truncated));
    let mut elf = HELLO.to_vec();
    elf[4] = 1;
    assert_eq!(load(&elf, 0).err(), Some(LoadError::Not64BitLittleEndian));
}

#[test]
fn a_segment_past_the_end_is_refused() {
    let cut = &HELLO[..0x140];
    assert!(matches!(
        load(cut, 0).err(),
        Some(LoadError::SegmentOutside(_))
    ));
}
