# Integer Rework: Decision Record

Version 0.1 of the hash and the cipher used `f64`, `sin`, `cos` and a Fourier transform. Two math libraries gave two different digests for the same message. This page used to invite someone to redo them on integers, and listed three possible designs. The work is done. This page now records what was chosen and why.

The code is [`src/athanor.rs`](src/athanor.rs). The byte-level description is in [SPECIFICATION.md](SPECIFICATION.md).

## The choice

**A sponge over an ARX permutation.** One 1024-bit state, sixteen 64-bit words. Additions, rotations and XORs mix it. The hash and the cipher are two uses of the same machine.

| Option | Why it was or was not chosen |
|---|---|
| **Sponge** | Chosen for the structure. The hash, the cipher, the tag, the key forge and the causal ids all need the same thing: take in any bytes, give out any number of bytes. One construction does all five, so there is one thing to test and one thing to attack. |
| **ARX** | Chosen for the permutation inside the sponge. No tables, short code, the same result on every platform, and a mixing function with years of public study that could be reused as it is. |
| **Feistel** | Not chosen. Its gift is that any round function becomes invertible. A stream cipher and a hash do not need to run backwards, and the hard part, a good round function, would still be ours to invent. |
| **A number-theoretic transform inside the hash** | Not chosen. It would make "Vibration" literal in stage II, but the transform is linear, so it adds no strength by itself and it is slower. The exact transform lives in `principles/vibration.rs`, where it has laws of its own. In the hash, "Vibration" is a metaphor and the code says so. |

Designing a new mixing function would have been the wrong kind of ambition. The function G is taken from BLAKE2b ([RFC 7693, section 3.1](https://www.rfc-editor.org/rfc/rfc7693#section-3.1)) without its message words.

## The parameters

**Capacity: 512 bits. Rate: 512 bits.** If the permutation behaved like a random one, generic attacks on a sponge would cost about 2^(capacity/2) = 2^256 calls ([Bertoni et al., 2008](https://doi.org/10.1007/978-3-540-78967-3_11)). For a 256-bit output the output length is then the limit: about 2^128 work to find a collision. Nobody has shown that this permutation behaves like a random one. The numbers say that the *structure* is not the weak point.

**Rounds: 14.** Twice seven. The analysis measures full diffusion after 2 rounds (`analysis.txt`, part 6), so 14 leaves 7 times that. BLAKE2b uses 12 rounds of the same function. Diffusion is not a bound on any attack, and the margin is a guess, not a proof.

**A different beat in every round.** Round r XORs r × `0x9e3779b97f4a7c15` into the rhythm word. Without it, all rounds would be equal, and a state made of four equal columns would stay that way forever.

**Padding: `0x01`, zeros, `0x80`.** Always added, so no two messages share a padded form. If only one byte is left in the block, it is `0x81`.

**Domains.** Hash, keystream, tag, forge and causal ids each start from a different capacity. The same bytes given to two of them give unrelated outputs. The hash of a message says nothing about a keystream.

**Encoding.** The cipher has three inputs. Gluing them together would make key `ab` with intent `c` equal to key `a` with intent `bc`. So the number of parts goes first, and before each part its length, all as 64-bit little-endian numbers. Different lists of parts always give different bytes. Version 0.1 had no such rule, and its way of adding bytes together made different intents collide.

**Nonce: 24 bytes, explicit, required.** Version 0.1 had none, so the same key and intent always gave the same keystream. 24 bytes is enough to pick at random: after 2^80 messages the odds of a repeat are about 2^-33.

**Authentication: available, separate.** `encipher` alone does not authenticate. `seal` adds a 256-bit tag over key, intent, nonce and ciphertext, computed in its own domain (encrypt, then authenticate). `open` checks the tag before it deciphers. The sponge gives this for free, so it was worth having. A single-pass duplex mode would be faster. Two passes are easier to describe and to check.

## What was kept

- The seven stages, with their names and principles.
- The seven parts of the state, one per principle. They are names for groups of words, and after one firing every word depends on every other. They are not seven engines.
- Encrypting and decrypting are the same act (*Solve et Coagula*).
- No cryptographic dependencies.
- The label: research artifact.

## The checklist from the old page

| Asked for | Result | How to check |
|---|---|---|
| Same bits on every platform | Same known answers in debug, release and wasm32, and from a separate Python program | `tests/kat.rs`, `tests/reference.py` |
| Avalanche 0.5 ± 0.01 on 10k inputs | 127.990 / 256 = 0.49996 on 100k inputs of 64 bytes | `analysis.txt`, part 1 |
| Uniform bytes | chi² of 215.9 for the hash and 239.4 for the keystream, 255 expected, standard deviation 22.6 | part 4 |
| Keystream period | See below | |
| Keystream looks random over large samples | 64 MiB, bytes and pairs | part 4 |
| No collisions in 10^6 inputs | Weak test: 256-bit collisions would never show up by chance. Collisions of 32-bit pieces match the birthday estimate | part 5 |
| 100 MB/s | Above it on the author's machine. Run it on yours | `cargo run --release --bin purify`, last lines |

**Period.** The keystream is the orbit of a permutation of 2^1024 states, so it does repeat in the end. For a random permutation, the odds that a given state sits on a cycle shorter than 2^k are about 2^(k−1024). This assumes that the permutation behaves like a random one. It is an argument and not a proof.

## Known limits

- No cryptanalysis: differential, linear, rotational, algebraic. Rotational attacks deserve a look first, because G has only the round constants to break the symmetry.
- The permutation is invertible and nothing is erased between firings. Whoever captures the full state can run the cipher backwards.
- No measurement of timing on compiled code.

## If you want to help

Attack it. Start with fewer rounds: `ferment(&mut state, rounds)` is public for that. A distinguisher on 3 or 4 rounds would already say something useful. Open an issue at <https://github.com/Jc-asastu/kybalion>.
