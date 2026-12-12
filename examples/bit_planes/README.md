# Bit planes

Draws the eight bit planes of any data: for each bit of a byte, a black-and-white picture of that
bit in every byte, a row of bytes to a row of pixels, white where the bit is set. The planes stand
in two rows of four:

```
bit 7  bit 6  bit 5  bit 4
bit 3  bit 2  bit 1  bit 0
```

When the width matches the data's record size, each field of the records becomes a column: a flag
is a white stripe in one plane, a counter's low bit a fine zebra, its high bits wide bands. Text has
bit 7 clear and bit 5 mostly set; noise looks like television snow in every plane.

![The bit planes of samples/records.bin at width 64 in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/bit_planes.wasm`.
2. Open a file and select the data.
3. Right-click › **Convert to › Bit planes** and pick a width, in bytes a row: **width 16** to
   **width 512**.

Try it on `samples/records.bin` at **width 32**, written by `samples/make_records.py`: 200 records
of 32 bytes, each a counter, a flag, a number and a name.

The picture shows at most eight rows of bytes for every byte of width, and at most 1 MiB in all:
2 KiB at width 16, 32 KiB at width 64, 512 KiB at width 256 and 1 MiB at width 512.
Select a later part of the data to see it. Pixels past the end of the data, and the gutters between
planes, are clear.

## What it shows you

- **Variants that change the size**: each width lays the planes out differently, so `image_size`
  reads the variant too.
- **A size known early**: the size follows from the length alone and stops growing once the most
  bytes are shown, so `image_size` asks for at most that much (`NeedMore`), within the 1 MiB it may
  ask for.
- **Images within the rules**: at most four times as tall as wide, so a narrow width never becomes
  a strip too long to see; `Rgba8` with clear gutters; `Filter::Pixelated` up to 1024 pixels wide,
  `Smooth` past that.
- **Arithmetic in `u64`**: positions are worked out in `u64`, since `usize` is 32 bits in wasm.

See [Images](../../README.md#images) in the guide.
