"""Writes pairs.bin: English text, a counter from 00 to FF, and the text again.

Prints how many distinct pairs of neighbouring bytes it holds and the most common pair, counted
here apart from the plugin, so its tests check the plugin against a second reading.

Run: python make_pairs.py
"""

from collections import Counter
from pathlib import Path

TEXT = (
    b"the digraph of a file plots every byte against the byte after it. "
    b"text keeps to the letters, so its pairs gather in one corner of the square. "
)

data = TEXT * 4 + bytes(range(256)) + TEXT
Path(__file__).with_name("pairs.bin").write_bytes(data)

pairs = Counter(zip(data, data[1:]))
(first, second), count = pairs.most_common(1)[0]
print(f"{len(data)} bytes, {len(pairs)} distinct pairs")
print(f"most common: {first:02X} {second:02X} ({bytes([first, second])!r}), {count} times")
