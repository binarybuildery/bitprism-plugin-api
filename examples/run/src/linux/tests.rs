use iced_x86::code_asm::{eax, edi, edx, qword_ptr, rax, rdi, rsi, rsp};

use crate::output::Stream;
use crate::stop::{Fault, Stop};
use crate::testing::{BASE, printed, run_code};

#[test]
fn writev_writes_each_buffer_in_turn() {
    let outcome = run_code(|a| {
        let mut hello = a.create_label();
        let mut world = a.create_label();
        a.lea(rax, qword_ptr(hello))?;
        a.mov(qword_ptr(rsp - 32), rax)?;
        a.mov(qword_ptr(rsp - 24), 7)?;
        a.lea(rax, qword_ptr(world))?;
        a.mov(qword_ptr(rsp - 16), rax)?;
        a.mov(qword_ptr(rsp - 8), 7)?;
        a.mov(eax, 20)?;
        a.mov(edi, 2)?;
        a.lea(rsi, qword_ptr(rsp - 32))?;
        a.mov(edx, 2)?;
        a.syscall()?;
        a.ret()?;
        a.set_label(&mut hello)?;
        a.db(b"Hello, ")?;
        a.set_label(&mut world)?;
        a.db(b"world!
")
    });
    assert_eq!(
        printed(&outcome),
        "Hello, world!
"
    );
    assert_eq!(outcome.output.chunks[0].0, Stream::Err);
    assert_eq!(outcome.stop, Stop::Returned(14));
}

#[test]
fn a_write_to_another_file_is_refused() {
    let outcome = run_code(|a| {
        a.mov(eax, 1)?;
        a.mov(edi, 7)?;
        a.syscall()?;
        a.ret()
    });
    assert_eq!(outcome.stop, Stop::Returned(-9_i64 as u64));
}

#[test]
fn brk_grows_the_heap_and_refuses_too_much() {
    let outcome = run_code(|a| {
        a.mov(eax, 12)?;
        a.xor(edi, edi)?;
        a.syscall()?;
        a.lea(rdi, qword_ptr(rax + 0x100))?;
        a.mov(eax, 12)?;
        a.syscall()?;
        a.mov(qword_ptr(rax - 8), rsp)?;
        a.mov(rdi, -1_i64)?;
        a.mov(eax, 12)?;
        a.syscall()?;
        a.ret()
    });
    assert_eq!(outcome.stop, Stop::Returned(BASE + 0x1000 + 0x100));
}

#[test]
fn an_unknown_syscall_stops_the_run() {
    let outcome = run_code(|a| {
        a.mov(eax, 39)?;
        a.syscall()?;
        a.ret()
    });
    assert_eq!(
        outcome.stop,
        Stop::Fault {
            rip: BASE + 5,
            fault: Fault::UnknownSyscall(39)
        }
    );
}
