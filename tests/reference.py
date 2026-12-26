"""Reference for the hash and the cipher, written from SPECIFICATION.md in kybalion.

It shares no code with the Rust crate and favours clarity over speed. It writes
the test vectors that tests/kat.rs checks:

    python tests/reference.py > tests/kat.txt

Lines, in hex, with "-" for no bytes:

    hash    message digest
    cipher  key intent nonce plaintext ciphertext tag
"""

import struct
import sys

MASK = 2**64 - 1
RATE = 64
HASH, KEYSTREAM, TAG = 1, 2, 3


def square_root_bits(n):
    """First 64 bits of the fractional part of the square root of n."""
    lo, hi = 0, n << 64
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if mid * mid <= n << 128:
            lo = mid
        else:
            hi = mid
    return lo & MASK


def rotate_right(x, n):
    return (x >> n | x << (64 - n)) & MASK


def mix(s, a, b, c, d):
    for first, second in ((32, 24), (16, 63)):
        s[a] = (s[a] + s[b]) & MASK
        s[d] = rotate_right(s[d] ^ s[a], first)
        s[c] = (s[c] + s[d]) & MASK
        s[b] = rotate_right(s[b] ^ s[c], second)


def permute(s):
    s = list(s)
    for beat in range(1, 15):
        s[12] ^= beat * 0x9E3779B97F4A7C15 & MASK
        for column in ((0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15)):
            mix(s, *column)
        for diagonal in ((0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)):
            mix(s, *diagonal)
    return s


def absorb(domain, message):
    s = [0] * 8 + [square_root_bits(p) for p in (2, 3, 5, 7, 11, 13, 17, 19)]
    s[13] ^= domain
    padded = bytearray(message + b"\x01")
    padded += bytes(-len(padded) % RATE)
    padded[-1] |= 0x80
    for start in range(0, len(padded), RATE):
        block = struct.unpack("<8Q", padded[start : start + RATE])
        s = permute([word ^ part for word, part in zip(s, block)] + s[8:])
    return s


def stone(domain, message):
    s = absorb(domain, message)
    return struct.pack("<4Q", *(s[i] ^ s[i + 4] for i in range(4)))


def stream(domain, message, length):
    s, out = absorb(domain, message), b""
    while len(out) < length:
        out += struct.pack("<8Q", *s[:8])
        s = permute(s)
    return out[:length]


def encode(*parts):
    number = lambda n: struct.pack("<Q", n)
    return number(len(parts)) + b"".join(number(len(p)) + p for p in parts)


def cipher(key, intent, nonce, plaintext):
    keystream = stream(KEYSTREAM, encode(key, intent, nonce), len(plaintext))
    ciphertext = bytes(p ^ k for p, k in zip(plaintext, keystream))
    return ciphertext, stone(TAG, encode(key, intent, nonce, ciphertext))


def main():
    def line(name, *fields):
        print(name, *(f.hex() or "-" for f in fields))

    def pattern(length, start=0):
        return bytes((start + 7 * i) % 256 for i in range(length))

    print("# Written by tests/reference.py. See that file for the format.")
    for message in [b"As above, so below"] + [pattern(n) for n in (0, 1, 7, 62, 63, 64, 65, 127, 128, 129, 1000)]:
        line("hash", message, stone(HASH, message))

    zero, count = bytes(24), bytes(range(24))
    cases = [
        (b"", b"", zero, b""),
        (b"As above, so below", b"protect the work", count, b"The Stone is a state of being."),
        # The same characters, split elsewhere; the same key, another nonce.
        (b"ab", b"c", zero, bytes(32)),
        (b"a", b"bc", zero, bytes(32)),
        (b"ab", b"c", count, bytes(32)),
        # The two intents that shared a keystream in intent-cipher 0.2.0.
        (b"my_key", b"ALLOW doctors to read this file.NEVER share it with any insurer.", zero, bytes(32)),
        (b"my_key", b"NEVER share it with any insurer.ALLOW doctors to read this file.", zero, bytes(32)),
    ]
    # Lengths around the 64-byte block, in every field.
    cases += [(pattern(n, 1), pattern(200 - n, 2), count, pattern(n, 3)) for n in (1, 63, 64, 65, 128, 200)]
    for case in cases:
        line("cipher", *case, *cipher(*case))


if __name__ == "__main__":
    sys.stdout.reconfigure(newline="\n")
    main()
