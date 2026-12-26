# Hermetic Computing: Specification v0.2

> "The lips of wisdom are closed, except to the ears of Understanding."
> *The Kybalion*

Part A gives the laws of the seven principles. Part B describes the hash, the cipher and the rest of the byte formats, in enough detail to write them again in another language. [`tests/reference.py`](tests/reference.py) was written from Part B and produces the known answers in [`tests/kat.txt`](tests/kat.txt).

**Law** means a statement that a wrong implementation breaks and that a test checks on random cases. **Metaphor** means a likeness that helps to explain and that no test can check. When a law is trivial, it says so.

The quotes are from The Kybalion (1908), chapter II.

---

# Part A. The seven principles

## I. Mentalism

> "THE ALL IS MIND; The Universe is Mental."

**Reading.** A value is what can be written down and read back. Its essence is a string of bytes.

```rust
trait Mentalism {
    fn to_essence(&self) -> Vec<u8>;
    fn from_essence(essence: &[u8]) -> Option<Self>;
    fn plane(&self) -> Plane;
}
```

| Law | | Conditions |
|---|---|---|
| M1 | `from_essence(to_essence(x)) = Some(x)` | Not NaN; nesting up to 64 levels |
| M2 | if `from_essence(b) = Some(x)` then `to_essence(x) = b` | None |

Together: the encoding is one-to-one, so a hash of the essence commits to the value. For byte strings both laws are trivial.

**Metaphor.** The planes (Physical, Mental, Spiritual). They are labels. Nothing is computed from them.

## II. Correspondence

> "As above, so below; as below, so above."

**Reading.** A map between two planes that keeps their structure: a homomorphism.

```rust
trait Correspondence<Above, Below> {
    type Gap;
    fn ascend(&self, below: &Below) -> Result<Above, Self::Gap>;
    fn descend(&self, above: &Above) -> Result<Below, Self::Gap>;
}
trait Homomorphism<Above, Below>: Correspondence<Above, Below> {
    fn join_above(&self, x: &Above, y: &Above) -> Above;
    fn join_below(&self, x: &Below, y: &Below) -> Below;
}
```

| Law | | Conditions |
|---|---|---|
| C1 | `ascend(join_below(x, y)) = join_above(ascend(x), ascend(y))` | For every `Homomorphism` |
| C2 | `descend(ascend(x)) = x` | When `descend` answers |
| C3 | Two homomorphisms in a row are a homomorphism | Same operation on the middle plane |

| Map | C1 | C2 |
|---|---|---|
| `AdditiveHomomorphism`: x → veil · x mod 2^64 | Always | Veil odd. If it is even, 2^t values share each image, where 2^t is the largest power of two that divides the veil |
| `HebrewGematria`: word → sum of its letters | Always (joining words adds values) | Never: many words share a value |
| `NumericBinaryCorrespondence`: 8 bytes ↔ number | Not claimed | Always |

A shift, x → x + k, obeys C2 and breaks C1. That is the impostor.

**Not claimed.** A homomorphism is not homomorphic encryption, which is a cipher with a key and a security definition. One known pair (x, veil · x) with x odd reveals the veil. Gematria is not a one-way function: spend the value on the largest letters first and you have a word.

## III. Vibration

> "Nothing rests; everything moves; everything vibrates."

**Reading.** The same sequence can be described by its values or by its frequencies.

`ntt` and `intt` are exact. They work modulo the prime p = 2^64 − 2^32 + 1, with ω = 7^((p−1)/n) as root of unity, for any length n that divides p − 1 (every power of two up to 2^32 does):

```
ntt(a)[k] = Σ a[i] · ω^(ik) mod p
```

| Law | |
|---|---|
| V1 | `intt(ntt(a)) = a` and `ntt(intt(a)) = a` |
| V2 | `ntt(x·a + y·b) = x·ntt(a) + y·ntt(b)` |
| V3 | `ntt(a ⊛ b) = ntt(a) · ntt(b)`, where ⊛ is cyclic convolution |

`Spectrum` is the discrete Fourier transform in floating point. It is there to be read and plotted.

| Law | |
|---|---|
| V4 | Bytes to spectrum to bytes loses nothing |
| V5 | For real data, bin n − k is the conjugate of bin k, so bins 0 to n/2 are enough |

V4 is tested for up to 200 bytes. Rounding errors grow with the length.

**Metaphors.** `resonates_with`, `harmonize`, `attune`. About 73% of the ratios between 1 and 2 count as "resonant".

## IV. Polarity

> "Everything is Dual; everything has poles; everything has its pair of opposites; like and unlike are the same; opposites are identical in nature, but different in degree."

**Reading.** Opposites are the ends of one scale, and a value sits somewhere on it.

| Law | | |
|---|---|---|
| P1 | `0 ≤ pole_position(x) ≤ 1` | |
| P2 | `transmute(x, 0) = x` | Trivial |
| P3 | `transmute(transmute(x, a), b) = transmute(x, a + b)` | Until a pole is hit. What is pushed past a pole is lost |
| P4 | `invert(invert(x)) = x` | |

The `Qubit` is α|0⟩ + β|1⟩ with complex α and β.

| Law | |
|---|---|
| P5 | Every gate keeps \|α\|² + \|β\|² = 1 |
| P6 | H H = I. On the Bloch sphere H is (x, y, z) → (z, −y, x) |
| P7 | H X H = Z and H Z H = X |
| P8 | Global phase, e^(it)\|ψ⟩, changes no probability, whatever gates follow |
| P9 | Relative phase does: \|+⟩ and \|−⟩ have equal odds, and after H they give 0 and 1 with certainty |
| P10 | Measuring twice gives the same answer twice |

These are textbook facts. A type that breaks them is not a qubit. The one in version 0.1 broke P7 and still passed P5 and H H = I, so no single law is enough.

**Metaphor.** "The qubit lives between the poles" is half of the truth. Position on the scale is one number. Relative phase is a second one, and the scale does not show it.

## V. Rhythm

> "Everything flows, out and in; everything has its tides; all things rise and fall; the pendulum-swing manifests in everything; the measure of the swing to the right is the measure of the swing to the left; rhythm compensates."

**Reading.** What returns after a fixed number of steps, and the problem of finding that number.

| Law | |
|---|---|
| R1 | After `period()` ticks the state is exactly the same |
| R2 | Half a period later the value is the opposite one |
| R3 | `value + amplitude · compensate() = 0` for a pendulum that swings freely |
| R4 | `detect_period` returns the least period of a sequence that repeats at least twice |

R1 to R3 are facts about the sine. R4 is the one with content.

**Metaphors.** The Law of Neutralization as constant-time code: nothing here measures execution time. Period finding as Shor's algorithm: `detect_period` reads the whole sequence, and Shor's algorithm exists for periods far too long for that.

## VI. Cause and Effect

> "Every Cause has its Effect; every Effect has its Cause; everything happens according to Law; Chance is but a name for Law not recognized."

**Reading.** A value that carries where it came from, and a ledger where nothing changes without showing.

| Law | |
|---|---|
| K1 | The id commits to the value, the description, the plane, the depth and every parent |
| K2 | A chain refuses an effect whose causes it does not hold |
| K3 | A chain with an altered event does not load |
| K4 | `trace(id)` returns the event and all of its ancestors, through every parent |
| K5 | `root()` changes when an event is changed, dropped, added or moved |

K1, K3 and K5 hold as long as nobody finds collisions in the hash.

**Not claimed.** The id covers the words of a description, not their truth. Whoever holds the whole chain can write a new consistent one, so the root has to be kept somewhere else. There are no signatures and no consensus.

## VII. Generation

> "Gender is in everything; everything has its Masculine and Feminine Principles; Gender manifests on all planes."

The Kybalion calls this principle Gender. Here it is called Generation, for the part of it that creates.

**Reading.** One force proposes, another decides. `create(seed) = form(generate(seed))`.

| Law | | |
|---|---|---|
| G1 | `create` is `form` after `generate` | Trivial: it is the default method |
| G2 | The creation is one of the possibilities, the first that fits | |
| G3 | Changing any bit of the entropy or the purpose changes the key completely | As far as the sponge mixes |
| G4 | (`ab`, `c`) and (`a`, `bc`) are different seeds | |
| G5 | A key forged below an order n is at least 1 and less than n, with no bias | |

**A definition, not a law.** `transcends(result, a, b)` is true when the result has a listed property that neither input has. 2 + 2 = 4 is a perfect square and 2 is not. The list is ours, so the "emergence" is relative to it.

---

# Part B. Byte formats

All numbers are little-endian. `⋘` and `⋙` are rotations of 64-bit words. Additions are modulo 2^64.

## 1. State

Sixteen 64-bit words, `s[0]` to `s[15]`. The rate is `s[0..8]` (64 bytes), the capacity is `s[8..16]`.

| Words | Component | Principle |
|---|---|---|
| 0–3 | essence | Mentalism |
| 4–7 | veil | Correspondence |
| 8–9 | spectrum | Vibration |
| 10–11 | poles | Polarity |
| 12 | rhythms | Rhythm |
| 13 | causal | Causality |
| 14–15 | seeds | Generation |

The components are names for groups of words. One firing mixes them all.

## 2. Mixing function

`mix(a, b, c, d)` is G from BLAKE2b (RFC 7693, section 3.1) without message words:

```
a = a + b;   d = (d ^ a) ⋙ 32
c = c + d;   b = (b ^ c) ⋙ 24
a = a + b;   d = (d ^ a) ⋙ 16
c = c + d;   b = (b ^ c) ⋙ 63
```

## 3. Permutation (one firing)

For round r = 1 to 14:

```
s[12] ^= r · 0x9e3779b97f4a7c15 mod 2^64                      the beat            V
mix (0,4,8,12)  (1,5,9,13)  (2,6,10,14)  (3,7,11,15)          Dissolution         II
mix (0,5,10,15) (1,6,11,12) (2,7,8,13)   (3,4,9,14)           Separation (which   III
                                                              words meet) and
                                                              Conjunction         IV
```

Each tuple gives the indices of a, b, c and d.

## 4. Start

`s[0..8] = 0`. `s[8..16]` holds the first 64 bits of the fractional parts of the square roots of 2, 3, 5, 7, 11, 13, 17 and 19. Then `s[13] ^= domain`:

| Domain | Number |
|---|---|
| Hash | 1 |
| Keystream | 2 |
| Tag | 3 |
| Forge | 4 |
| Cause | 5 |

## 5. Absorbing (Calcination, I)

Append `0x01`, then zeros until the length is a multiple of 64, then OR the last byte with `0x80`. For each block of 64 bytes, XOR its eight words into `s[0..8]` and fire.

## 6. Output

- **Stone** (32 bytes): the words `s[i] ^ s[i+4]` for i = 0 to 3 (Distillation, VI), written as bytes (Coagulation, VII).
- **Stream** (any length): write `s[0..8]` as 64 bytes, fire, repeat.

## 7. Lists of parts

`encode(p1, …, pn)` = n as 8 bytes, then for each part its length as 8 bytes and its content. Different lists have different encodings.

## 8. The Hermetic Hash

`hash(m)` = stone of domain Hash over m.

## 9. The Magnum Opus

The key and the intent have any length. The nonce has 24 bytes.

```
keystream  = stream of domain Keystream over encode(key, intent, nonce)
ciphertext = plaintext ^ keystream
tag        = stone of domain Tag over encode(key, intent, nonce, ciphertext)
sealed     = ciphertext || tag
```

`open` recomputes the tag, compares all 32 bytes, and only then deciphers.

A nonce must not repeat under the same key and intent. Keys of low entropy, such as passwords, can be guessed: there is no slow key derivation here.

## 10. Key forge

```
candidate(i) = first L bytes of the stream of domain Forge
               over encode(entropy, purpose, order, L, i)
```

L and i are 8 bytes each. For a symmetric key, the order is empty, and the key is candidate 0. For a key below an order (big-endian, without leading zeros), L is the length of the order. The bits of the first byte above the top bit of the order are cleared, and the key is the first of 128 candidates that is not zero and is below the order.

## 11. Causal ids

```
id   = stone of domain Cause over encode(essence, description, plane, depth, parent ids…)
root = stone of domain Cause over encode(all ids in order)
```

The plane is one byte (Physical 0, Mental 1, Spiritual 2). The depth is 4 bytes: 0 for a first cause, otherwise one more than the deepest parent.

An `id` always has at least 4 parts, and its fourth part has 4 bytes. A `root` has parts of 32 bytes only. The two are never the same input.

## 12. Essences

- Integers and `f64`: their little-endian bytes. Strings: UTF-8.
- `Information`: a tag byte, then: Void `0`, nothing. Number `1`, 8 bytes. Symbol `2`, length (8 bytes) and UTF-8. Composite `3`, count (8 bytes) and the essences of its parts.
- An essence does not carry its type. The `u64` 1 and the bytes `01 00 00 00 00 00 00 00` have the same one.

---

# Part C. What this does not specify

Security. No attack has been tried by anyone but the author, no bound is proved, and the statistics in [`analysis.txt`](analysis.txt) can only show failures. The reasons for the design are in [INTEGER-REWORK.md](INTEGER-REWORK.md).
