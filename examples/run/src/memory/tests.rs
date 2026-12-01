use super::{MAX_PAGES, Memory, OutOfMemory, PAGE_SIZE, Unmapped, page_end};

#[test]
fn mapped_memory_starts_zeroed_and_keeps_what_is_written() {
    let mut memory = Memory::default();
    memory.map(0x1000, 16).expect("maps");
    assert_eq!(memory.read_uint(0x1000, 8), Ok(0));
    memory.write_uint(0x1004, 4, 0xDEAD_BEEF).expect("writes");
    assert_eq!(memory.read_uint(0x1004, 4), Ok(0xDEAD_BEEF));
    assert_eq!(memory.read_uint(0x1003, 2), Ok(0xEF00));
}

#[test]
fn an_access_across_pages_reads_both() {
    let mut memory = Memory::default();
    memory.map(PAGE_SIZE - 2, 4).expect("maps two pages");
    memory
        .write_uint(PAGE_SIZE - 2, 4, 0x0403_0201)
        .expect("writes across");
    assert_eq!(memory.read_uint(PAGE_SIZE - 2, 4), Ok(0x0403_0201));
}

#[test]
fn an_unmapped_byte_names_its_address() {
    let mut memory = Memory::default();
    memory.map(0, 1).expect("maps");
    assert_eq!(
        memory.read_uint(PAGE_SIZE - 1, 2),
        Err(Unmapped { address: PAGE_SIZE })
    );
    assert_eq!(
        memory.write_uint(0x5000, 1, 0),
        Err(Unmapped { address: 0x5000 })
    );
}

#[test]
fn mapping_again_keeps_the_bytes() {
    let mut memory = Memory::default();
    memory.map(0, 8).expect("maps");
    memory.write_uint(0, 1, 7).expect("writes");
    memory.map(0, PAGE_SIZE * 2).expect("maps more");
    assert_eq!(memory.read_uint(0, 1), Ok(7));
}

#[test]
fn fetch_stops_before_an_unmapped_page() {
    let mut memory = Memory::default();
    memory.map(0, PAGE_SIZE).expect("maps");
    let mut out = [0; 15];
    assert_eq!(memory.fetch(PAGE_SIZE - 3, &mut out), 3);
}

#[test]
fn mapping_is_capped() {
    let mut memory = Memory::default();
    let cap = MAX_PAGES as u64 * PAGE_SIZE;
    assert_eq!(memory.map(0, cap), Ok(()));
    assert_eq!(memory.map(cap, 1), Err(OutOfMemory));
    assert_eq!(Memory::default().map(u64::MAX, 2), Err(OutOfMemory));
    assert_eq!(Memory::default().map(0, 1 << 60), Err(OutOfMemory));
}

#[test]
fn page_end_rounds_up() {
    assert_eq!(page_end(0), 0);
    assert_eq!(page_end(1), PAGE_SIZE);
    assert_eq!(page_end(PAGE_SIZE), PAGE_SIZE);
}
