"""Writes blocks.bin: seven 256-byte blocks of known entropy, then 100 bytes of text.

Prints each block's Shannon entropy in bits per byte, computed here apart from the plugin, so its
tests check the plugin against a second reading.

Run: python make_blocks.py
"""

import hashlib
import math
from collections import Counter
from pathlib import Path

TEXT = (
    b"Entropy measures how unpredictable each byte is. English text uses few letters, "
    b"so it sits near four bits a byte; compressed data uses all of them evenly. "
)


def keystream(length):
    """Bytes that look random: SHA-256 of a counter, chained."""
    out = b""
    counter = 0
    while len(out) < length:
        out += hashlib.sha256(counter.to_bytes(8, "little")).digest()
        counter += 1
    return out[:length]


def entropy(block):
    n = len(block)
    return sum(c / n * math.log2(n / c) for c in Counter(block).values())


blocks = [
    ("zeros", bytes(256)),
    ("two values", bytes([0x55, 0xAA]) * 128),
    ("text", (TEXT * 3)[:256]),
    ("sixteen values", bytes(range(16)) * 16),
    ("counter", bytes(range(256))),
    ("keystream", keystream(256)),
    ("long keystream", keystream(256 * 17)[-256:]),
]
tail = TEXT[:100]

data = b"".join(block for _, block in blocks) + tail
Path(__file__).with_name("blocks.bin").write_bytes(data)
for name, block in blocks + [("tail", tail)]:
    print(f"{name:>15}: {entropy(block):.4f}")
