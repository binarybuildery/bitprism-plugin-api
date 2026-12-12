"""Prints the mean entropy of random blocks of 100, 256 and 1024 bytes, by Monte Carlo.

The plugin works these out by formula; its tests compare that with what this script prints.

Run: python random_entropy.py
"""

import math
import random
from collections import Counter

rng = random.Random(5)


def entropy(block):
    n = len(block)
    return sum(c / n * math.log2(n / c) for c in Counter(block).values())


for n, blocks in [(100, 20000), (256, 20000), (1024, 3000)]:
    mean = sum(entropy([rng.randrange(256) for _ in range(n)]) for _ in range(blocks)) / blocks
    print(f"{n:>5} bytes: {mean:.4f} ({blocks} blocks)")
