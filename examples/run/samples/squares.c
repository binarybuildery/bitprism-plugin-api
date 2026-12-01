/* Hello, world in C without a C library: a greeting, the first squares, then exit. */

static long syscall3(long number, long a, long b, long c) {
    long result;
    __asm__ volatile("syscall"
                     : "=a"(result)
                     : "a"(number), "D"(a), "S"(b), "d"(c)
                     : "rcx", "r11", "memory");
    return result;
}

static unsigned long length(const char *text) {
    unsigned long n = 0;
    while (text[n]) {
        n++;
    }
    return n;
}

static void print(const char *text) {
    syscall3(1, 1, (long)text, (long)length(text));
}

static const char *decimal(unsigned long value, char *end) {
    *--end = 0;
    do {
        *--end = (char)('0' + value % 10);
        value /= 10;
    } while (value);
    return end;
}

void _start(void) {
    char digits[24];
    print("Hello, world!\n");
    print("squares:");
    for (unsigned long i = 1; i <= 10; i++) {
        print(" ");
        print(decimal(i * i, digits + sizeof digits));
    }
    print("\n");
    syscall3(60, 0, 0, 0);
    __builtin_unreachable();
}
