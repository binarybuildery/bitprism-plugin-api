# IPv4

Shows every 4 bytes as an IPv4 address, such as `192.168.0.1`, and lets you type new ones.

![IPv4 addresses in BitPrism](screenshot.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/ip_address.wasm`.
2. Open any file and select some bytes.
3. Right-click › **Convert to › IPv4**, or press `c i` (Vim keymap) / `ctrl+t i` (Standard).
4. Edit a cell and type an address like `10.0.0.1` to change its bytes.

## What it shows you

The simplest complete plugin, in one file:

- **Cells of a fixed size**: each cell is 32 bits (`bits_per_cell: 32`).
- **Typing values**: `encode` turns `a.b.c.d` back into 4 bytes. `input_pattern` stops keys that
  can't make an address, and `encode` still checks each number is at most 255.
- **A default key**: `key: Some('i')`.
- **Short cells**: a cell cut off at the end of the data shows `?.?.?.?`, dimmed.

See [Cells](../../README.md#cells) and [Typing values](../../README.md#typing-values) in the guide.
