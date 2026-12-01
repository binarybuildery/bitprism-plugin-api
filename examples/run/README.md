# Run

Runs x86-64 code inside BitPrism and shows what it printed, like a terminal. Select a small static
Linux program (or a piece of plain code) and see its output and how it ended.

![A program's output in BitPrism](screenshot.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/run.wasm`.
2. Open [`assets/bin/squares_x86_64.elf`](../../assets/bin/squares_x86_64.elf) and select all of it.
3. Right-click › **Convert to › Run › x86-64**.

The sample programs are built from [`samples/`](samples) with `samples/build.sh` (needs clang and
lld).

## What it can run

A small interpreter for user-mode integer code. It starts a static ELF executable at its entry
point, or plain code at its first byte. It knows the Linux system calls `read` (always at the end
of input), `write`, `writev`, `brk`, `arch_prctl` and `exit`; any other stops the run. A run stops
after 2 million instructions.

It is an example, not a full emulator: no floating point, no dynamic linking, no files.

## What it shows you

- **Lines of text**: the variant has `shown_as: text`, and `text` returns lines of colored spans.
  The program's output is plain, the line about how it ended is colored.
- **A bigger plugin**: the logic is split into modules (CPU, memory, ELF loading, system calls),
  each with its own tests.

See [Text](../../README.md#text) in the guide.
