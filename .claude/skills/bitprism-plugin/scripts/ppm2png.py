"""Converts a binary PPM (P6) or PGM (P5) to PNG, with the standard library only, so an image
plugin's preview can be looked at:

    python ppm2png.py picture.ppm [picture.png]
"""

import struct
import sys
import zlib
from pathlib import Path


def read_netpbm(data):
    """(width, height, channels, pixels) of a P5 or P6 file with 8-bit samples."""
    fields, at = [], 0
    while len(fields) < 4:
        while data[at : at + 1].isspace():
            at += 1
        if data[at : at + 1] == b"#":
            at = data.index(b"\n", at)
            continue
        end = at
        while not data[end : end + 1].isspace():
            end += 1
        fields.append(data[at:end])
        at = end
    magic, width, height, maximum = fields[0], int(fields[1]), int(fields[2]), int(fields[3])
    if magic not in (b"P5", b"P6") or maximum > 255:
        sys.exit("only 8-bit binary PGM (P5) and PPM (P6) are read")
    channels = 3 if magic == b"P6" else 1
    pixels = data[at + 1 : at + 1 + width * height * channels]
    return width, height, channels, pixels


def png(width, height, channels, pixels):
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    color_type = 2 if channels == 3 else 0
    row = width * channels
    raw = b"".join(b"\0" + pixels[y * row : (y + 1) * row] for y in range(height))
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    source = Path(sys.argv[1])
    target = Path(sys.argv[2]) if len(sys.argv) == 3 else source.with_suffix(".png")
    target.write_bytes(png(*read_netpbm(source.read_bytes())))
    print(target)


main()
