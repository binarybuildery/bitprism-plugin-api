# Hello, world as a static Linux x86-64 executable: write, then exit.
    .intel_syntax noprefix
    .globl _start
    .text
_start:
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + message]
    mov edx, offset length
    syscall
    mov eax, 60
    xor edi, edi
    syscall

    .section .rodata
message:
    .ascii "Hello, world!\n"
    .set length, . - message
