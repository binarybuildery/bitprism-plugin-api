"""Writes records.bin: 200 records of 32 bytes, the kind of table bit planes make plain.

Each record: byte 0 counts up from 0, byte 1 is the flag 0x80, bytes 2-3 a little-endian number
growing by 1000 each record, then 28 bytes of a name in ASCII padded with spaces. Its tests read
the planes against this layout, written apart from the plugin.

Run: python make_records.py
"""

from pathlib import Path

RECORD = 32
NAMES = [b"alpha", b"bravo", b"charlie", b"delta", b"echo", b"foxtrot"]

records = []
for index in range(200):
    name = NAMES[index % len(NAMES)] + b" #" + str(index).encode()
    record = bytes([index, 0x80]) + (index * 1000 % 65536).to_bytes(2, "little")
    record += name.ljust(RECORD - 4, b" ")
    assert len(record) == RECORD
    records.append(record)

Path(__file__).with_name("records.bin").write_bytes(b"".join(records))
print(f"{len(records)} records of {RECORD} bytes")
