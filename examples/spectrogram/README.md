# Spectrogram

Draws a spectrogram of audio: time from left to right, frequency from the bottom up, loudness as
color. Reads WAV files, and raw samples with no header, so it also finds sound, or any signal,
inside other data.

![The spectrogram of samples/chirp.wav in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/spectrogram.wasm`.
2. Open [`samples/chirp.wav`](samples/chirp.wav) and select all of it.
3. Right-click › **Convert to › Spectrogram › WAV**.

The sample (written by [`samples/make_chirp.py`](samples/make_chirp.py)) is a rising sweep, a chord
with its overtones, a burst of noise and a quiet steady tone.

| Variant | Reads |
|---------|-------|
| WAV | PCM WAV files of 8, 16, 24 or 32 bits, and float ones of 32 or 64, any number of channels (mixed to one) |
| raw › s16 LE, s16 BE, u8, f32 LE | one channel of samples, no header |

The picture is always 1024 × 512: 512 frequencies, from none at the bottom to half the sample rate
at the top, and 1024 columns spread over the whole sound. Each column averages the spectra of up
to 16 windows of 1024 samples, so long audio skips between them. Colors run from black, 90 dB
below the loudest point, to pale yellow.

## What it shows you

- **Images of a fixed size**: `image_size` only checks that the data looks like audio, so it never
  needs more than the WAV header.
- **Variants in a group**: the raw variants sit in a `raw` submenu (`Variant::group`).
- **Bounded work**: at most 16 384 transforms whatever the length, and samples are read where they
  lie rather than copied out. 256 MiB takes under a second in wasm (timed under Node), inside the
  5 s an `image` call may take.
- **32-bit sums**: `usize` has 32 bits in wasm, so sample positions are multiplied in `u64`.
- **Saying why**: a compressed WAV, an unknown sample size or too few samples are each
  `Invalid { reason }`.

See [Images](../../README.md#images) and [Variants](../../README.md#variants) in the guide.
