use iced_x86::code_asm::{
    ah, al, ax, byte_ptr, cl, eax, ebx, ecx, edx, qword_ptr, r8, rax, rbx, rcx, rdi, rdx, rsi, rsp,
};

use crate::stop::{Access, Fault, Stop};
use crate::testing::{BASE, TEST_STEP_LIMIT, run_code};

/// What `rax` held when the code, run as a function, returned.
fn returned(stop: &Stop) -> u64 {
    match stop {
        Stop::Returned(value) => *value,
        other => panic!("the code did not return: {other}"),
    }
}

#[test]
fn a_32_bit_write_clears_the_upper_half() {
    let outcome = run_code(|a| {
        a.mov(rax, -1_i64)?;
        a.mov(eax, 5)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 5);
}

#[test]
fn byte_and_word_writes_keep_the_rest() {
    let outcome = run_code(|a| {
        a.mov(rax, 0x1122_3344_5566_7788_i64)?;
        a.mov(al, 0)?;
        a.mov(ah, 0xAA)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 0x1122_3344_5566_AA00);
    let outcome = run_code(|a| {
        a.mov(rax, -1_i64)?;
        a.mov(ax, 0xBEEF)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 0xFFFF_FFFF_FFFF_BEEF);
}

#[test]
fn a_loop_sums_its_counter() {
    let outcome = run_code(|a| {
        let mut again = a.create_label();
        a.mov(ecx, 10)?;
        a.xor(eax, eax)?;
        a.set_label(&mut again)?;
        a.add(rax, rcx)?;
        a.dec(rcx)?;
        a.jnz(again)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 55);
    assert_eq!(outcome.steps, 2 + 3 * 10 + 1);
}

#[test]
fn calls_return_and_the_stack_keeps_values() {
    let outcome = run_code(|a| {
        let mut double = a.create_label();
        a.mov(eax, 21)?;
        a.push(rbx)?;
        a.mov(ebx, 7)?;
        a.call(double)?;
        a.add(rax, rbx)?;
        a.pop(rbx)?;
        a.ret()?;
        a.set_label(&mut double)?;
        a.add(rax, rax)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 49);
}

#[test]
fn divides_give_quotient_and_rest() {
    let outcome = run_code(|a| {
        a.mov(eax, 100)?;
        a.xor(edx, edx)?;
        a.mov(ecx, 7)?;
        a.div(rcx)?;
        a.imul_3(rax, rax, 1000)?;
        a.add(rax, rdx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 14_002);
    let outcome = run_code(|a| {
        a.mov(rax, -7_i64)?;
        a.cqo()?;
        a.mov(ecx, 2)?;
        a.idiv(rcx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop) as i64, -3);
}

#[test]
fn dividing_by_zero_stops_the_run() {
    let outcome = run_code(|a| {
        a.xor(ecx, ecx)?;
        a.div(rcx)?;
        a.ret()
    });
    assert_eq!(
        outcome.stop,
        Stop::Fault {
            rip: BASE + 2,
            fault: Fault::DivideError
        }
    );
}

#[test]
fn a_widening_multiply_fills_rdx() {
    let outcome = run_code(|a| {
        a.mov(rax, 1_i64 << 62)?;
        a.mov(ecx, 8)?;
        a.mul(rcx)?;
        a.mov(rax, rdx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 2);
}

#[test]
fn conditions_set_and_move() {
    let outcome = run_code(|a| {
        a.mov(ecx, 3)?;
        a.cmp(rcx, -1)?;
        a.setl(al)?;
        a.movzx(ebx, al)?;
        a.mov(edx, 40)?;
        a.cmovg(rax, rdx)?;
        a.add(rax, rbx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 40);
}

#[test]
fn sign_and_zero_extension() {
    let outcome = run_code(|a| {
        a.mov(cl, 0xFE)?;
        a.movsx(rax, cl)?;
        a.movzx(edx, cl)?;
        a.add(rax, rdx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 0xFE - 2);
}

#[test]
fn string_stores_and_copies_repeat() {
    let outcome = run_code(|a| {
        let mut buffer = a.create_label();
        let mut copy = a.create_label();
        a.lea(rdi, qword_ptr(buffer))?;
        a.mov(eax, 0x41)?;
        a.mov(ecx, 4)?;
        a.rep().stosb()?;
        a.lea(rsi, qword_ptr(buffer))?;
        a.lea(rdi, qword_ptr(copy))?;
        a.mov(ecx, 4)?;
        a.rep().movsb()?;
        a.mov(eax, qword_ptr(copy))?;
        a.ret()?;
        a.set_label(&mut buffer)?;
        a.db(&[0; 8])?;
        a.set_label(&mut copy)?;
        a.db(&[0; 8])
    });
    assert_eq!(returned(&outcome.stop), 0x4141_4141);
}

#[test]
fn shifts_and_rotates() {
    let outcome = run_code(|a| {
        a.mov(eax, 1)?;
        a.shl(rax, 40)?;
        a.mov(cl, 8)?;
        a.shr(rax, cl)?;
        a.rol(rax, 4)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 1 << 36);
}

#[test]
fn a_byte_compare_reads_memory() {
    let outcome = run_code(|a| {
        let mut text = a.create_label();
        let mut scan = a.create_label();
        a.lea(rsi, qword_ptr(text))?;
        a.mov(rdx, -1_i64)?;
        a.set_label(&mut scan)?;
        a.cmp(byte_ptr(rsi + rdx + 1), 0)?;
        a.lea(rdx, qword_ptr(rdx + 1))?;
        a.jne(scan)?;
        a.mov(rax, rdx)?;
        a.ret()?;
        a.set_label(&mut text)?;
        a.db(b"seven..\0")
    });
    assert_eq!(returned(&outcome.stop), 7);
}

#[test]
fn an_unsupported_instruction_is_named() {
    let outcome = run_code(|a| {
        a.cpuid()?;
        a.ret()
    });
    assert_eq!(
        outcome.stop,
        Stop::Fault {
            rip: BASE,
            fault: Fault::Unsupported("cpuid".to_owned())
        }
    );
}

#[test]
fn a_stray_pointer_faults() {
    let outcome = run_code(|a| {
        a.xor(r8, r8)?;
        a.mov(rax, qword_ptr(r8))?;
        a.ret()
    });
    assert_eq!(
        outcome.stop,
        Stop::Fault {
            rip: BASE + 3,
            fault: Fault::Unmapped {
                access: Access::Read,
                address: 0
            }
        }
    );
}

#[test]
fn jumping_to_unmapped_code_faults_on_fetch() {
    let outcome = run_code(|a| {
        a.mov(eax, 0x5000_0000)?;
        a.jmp(rax)
    });
    assert_eq!(
        outcome.stop,
        Stop::Fault {
            rip: 0x5000_0000,
            fault: Fault::Unmapped {
                access: Access::Fetch,
                address: 0x5000_0000
            }
        }
    );
}

#[test]
fn an_endless_loop_reaches_the_step_limit() {
    let outcome = run_code(|a| {
        let mut forever = a.create_label();
        a.set_label(&mut forever)?;
        a.jmp(forever)
    });
    assert_eq!(outcome.stop, Stop::StepLimit(TEST_STEP_LIMIT));
}

#[test]
fn a_long_repeat_counts_each_round_as_a_step() {
    let outcome = run_code(|a| {
        a.mov(rdi, rsp)?;
        a.sub(rdi, 0x8_0000)?;
        a.mov(rcx, 1_i64 << 40)?;
        a.rep().stosb()?;
        a.ret()
    });
    assert_eq!(outcome.stop, Stop::StepLimit(TEST_STEP_LIMIT));
}

#[test]
fn a_repeat_runs_its_rounds_without_stepping_one_by_one_yet_counts_each() {
    let rounds: u64 = 0x1_0000;
    let outcome = run_code(|a| {
        a.mov(rdi, rsp)?;
        a.sub(rdi, 0x8_0000)?;
        a.mov(rcx, rounds)?;
        a.rep().stosb()?;
        a.mov(rax, rcx)?;
        a.ret()
    });
    assert_eq!(returned(&outcome.stop), 0);
    assert_eq!(outcome.steps, 3 + rounds + 2);
}

#[test]
fn a_repeat_that_faults_stops_at_the_round_that_faulted() {
    let outcome = run_code(|a| {
        a.mov(rdi, rsp)?;
        a.mov(ecx, 64)?;
        a.rep().stosb()?;
        a.ret()
    });
    let Stop::Fault { fault, .. } = outcome.stop else {
        panic!("the store runs off the stack: {}", outcome.stop);
    };
    assert_eq!(
        fault,
        Fault::Unmapped {
            access: Access::Write,
            address: 0x7FFF_FFFF_0000
        }
    );
    assert_eq!(
        outcome.steps,
        2 + 8,
        "the 8 rounds up to the top of the stack"
    );
}
