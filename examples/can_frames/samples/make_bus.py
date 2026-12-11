"""Writes bus.bin: a made-up CAN bus capture, one bit per bit time, recessive 1, dominant 0.

Bit i of the capture is bit i % 8 of byte i // 8, as BitPrism packs bits. Written apart from the
plugin, so its tests check the plugin against a second reading of the standard.

Run: python make_bus.py
"""

from pathlib import Path

CRC15_POLY = 0x4599


def bits_of(value, count):
    """`count` bits of `value`, most significant first."""
    return [(value >> (count - 1 - i)) & 1 for i in range(count)]


def crc15(bits):
    crc = 0
    for bit in bits:
        feedback = bit ^ (crc >> 14)
        crc = (crc << 1) & 0x7FFF
        if feedback:
            crc ^= CRC15_POLY
    return crc


def stuff(bits):
    """After five equal bits, one of the other value."""
    out, run, previous = [], 0, None
    for bit in bits:
        out.append(bit)
        run = run + 1 if bit == previous else 1
        previous = bit
        if run == 5:
            out.append(1 - bit)
            previous, run = 1 - bit, 1
    return out


def frame(can_id, data=b"", extended=False, remote=False, dlc=None, acked=True, crc_error=False):
    """A whole frame, from start of frame to the end of its intermission."""
    dlc = len(data) if dlc is None else dlc
    head = [0]
    if extended:
        head += bits_of(can_id >> 18, 11) + [1, 1] + bits_of(can_id & 0x3FFFF, 18)
        head += [int(remote), 0, 0]
    else:
        head += bits_of(can_id, 11) + [int(remote), 0, 0]
    head += bits_of(dlc, 4)
    for byte in data:
        head += bits_of(byte, 8)
    crc = crc15(head) ^ (1 if crc_error else 0)
    stuffed = stuff(head + bits_of(crc, 15))
    return stuffed + [1, 0 if acked else 1, 1] + [1] * 7 + [1] * 3


def idle(count):
    return [1] * count


def stuff_after_crc():
    """A frame of 100#xx whose CRC ends in five equal bits, so a stuff bit follows it."""
    for value in range(256):
        head = [0] + bits_of(0x100, 11) + [0, 0, 0] + bits_of(1, 4) + bits_of(value, 8)
        sent = head + bits_of(crc15(head), 15)
        # The last CRC bit, then a stuff bit: two more than without that last bit.
        if len(stuff(sent)) == len(stuff(sent[:-1])) + 2:
            return value
    raise SystemExit("no such frame")


def main():
    special = stuff_after_crc()
    bus = idle(20)
    bus += frame(0x123, bytes.fromhex("DEADBEEF"))
    bus += idle(12)
    bus += frame(0x7FF)
    bus += frame(0x000, bytes(8))
    bus += idle(4)
    bus += frame(0x1F334455, bytes.fromhex("1122334455667788"), extended=True)
    bus += frame(0x321, remote=True, dlc=4)
    bus += frame(0x0A5, bytes.fromhex("C0FFEE"), crc_error=True)
    bus += frame(0x456, b"\x01", acked=False)
    bus += frame(0x100, bytes([special]))
    bus += frame(0x5A5, bytes(range(1, 9)), dlc=12)
    # A frame broken off by an error flag (six dominant bits) and its delimiter (eight recessive).
    bus += frame(0x222, b"\x42")[:20] + [0] * 6 + [1] * 8
    bus += idle(9)
    bus += idle(-len(bus) % 8)
    print(f"100#{special:02X} has a stuff bit after its CRC")

    data = bytearray((len(bus) + 7) // 8)
    for index, bit in enumerate(bus):
        data[index // 8] |= bit << (index % 8)
    out = Path(__file__).with_name("bus.bin")
    out.write_bytes(data)
    print(f"{out.name}: {len(bus)} bits")


main()
