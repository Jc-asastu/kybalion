# Hermetic Computing

**The Seven Hermetic Principles, read as Rust traits with laws that can fail.**

A research artifact and a teaching tool. Not production cryptography.

**[Interactive Playground](https://jc-asastu.github.io/kybalion/)** | [Specification](SPECIFICATION.md) | [Paper (draft)](paper/hermetic-computing.md) | [Research notes](RESEARCH.md) | [Genesis](GENESIS.md) | [Opus, the collaboration story](https://github.com/Jc-asastu/opus)

[![The qubit in the playground: prepare states, apply gates, measure](docs/qubit-demo.gif)](https://jc-asastu.github.io/kybalion/)

*Click the qubit to enter the playground. It is page V of the codex.*

> **Status.** Nobody has cryptanalysed the hash or the cipher in this repository. Do not protect real data with them. Use an audited library (`ring`, `rustls`, `age`, `libsodium`).

---

## What this is

The Kybalion (1908) lists seven principles. This project gives each one a Rust trait, and gives each trait laws: statements that a wrong implementation breaks. Property tests check every law on thousands of random cases. For each principle there is also an impostor, something that looks right and breaks the law, to show that the test can fail.

Where a hermetic idea does not carry a law, the text says so and calls it a metaphor.

| Principle | Reading | Laws | Only a metaphor |
|---|---|---|---|
| **Mentalism** | A value is what can be written down and read back | Encoding loses nothing; each value has one encoding | The three planes |
| **Correspondence** | A map that keeps structure (homomorphism) | `veil(a) + veil(b) = veil(a + b)`; the way back exists when the veil is odd | Any link to homomorphic *encryption* |
| **Vibration** | The same data, seen as values or as frequencies | Exact transform in integers (NTT): there and back, linear, convolution | Resonance, harmony |
| **Polarity** | Opposites are two ends of one scale | Qubit with complex amplitudes: `H² = I`, `HXH = Z`, global phase is invisible, relative phase is not | "Between the poles" as a full picture of a qubit |
| **Rhythm** | What returns after a fixed number of steps | Exact return; equal swings; the least period is found | Constant-time code; Shor's algorithm |
| **Causality** | A value that carries where it came from | Ids commit to value, parents and description; altered chains do not load | Blockchain: there is no consensus and no signature |
| **Generation** | One force proposes, another decides | The whole seed counts; the form is kept; no bias from the choice | Emergence is a definition, not a law |

The laws are written at the top of each file in [`src/principles`](src/principles), and tested in [`tests/laws.rs`](tests/laws.rs). Some are simple, and the files say which.

The contribution is the reading. The mathematics is old and none of the cryptography is new.

---

## Two artifacts

Both use one engine, the [athanor](src/athanor.rs): a sponge over a 1024-bit permutation made of additions, rotations and XORs. It uses integers only, so the output does not depend on a math library. The mixing step is the function G of BLAKE2b ([RFC 7693](https://www.rfc-editor.org/rfc/rfc7693)). The reasons for each choice are in [INTEGER-REWORK.md](INTEGER-REWORK.md).

### The Hermetic Hash (256 bits)

```
Calcination → Dissolution → Separation → Conjunction → Fermentation → Distillation → Coagulation
```

```rust
use hermetic::composition::{hermetic_hash::hermetic_hash, to_hex};

let stone = hermetic_hash(b"As above, so below");
assert_eq!(to_hex(&stone), "35c1fd3803ee7de7642638ee95598e26ec44438f2581eb0b4ae0675ecbee0994");
```

### The Magnum Opus (stream cipher)

A key, an intent and a nonce go in, a keystream comes out. The **intent** is extra key material that people can read: say why you encrypt, and the reader has to say it too. The cipher does not understand the words. It only makes sure that different bytes are a different input.

```rust
use hermetic::composition::magnum_opus::{encipher, open, seal, NONCE_LEN};

// Pick a new random nonce for every message. Reusing one reveals the XOR of the messages.
let nonce: [u8; NONCE_LEN] = random_bytes();

let sealed = seal(b"my key", b"protect medical records", &nonce, b"the message");
assert_eq!(open(b"my key", b"protect medical records", &nonce, &sealed).unwrap(), b"the message");
assert_eq!(open(b"my key", b"sell medical records", &nonce, &sealed), None);
```

`encipher` and `decipher` do the same without the 32-byte tag. They do not notice a changed message.

Encryption that enforces a purpose with a proof exists: attribute-based and functional encryption. This is not that.

---

## Check it yourself

```bash
git clone https://github.com/Jc-asastu/kybalion.git
cd kybalion

cargo test                                    # laws, attacks, known answers
cargo run --bin principles                    # a walk through the seven principles
cargo run --release --bin purify              # the statistics in analysis.txt
wasm-pack test --node -- --test kat           # the same known answers in WebAssembly
python tests/reference.py | diff - tests/kat.txt   # and from a separate Python program
node playground/check.mjs                     # and from the file the playground loads
```

What the analysis says ([`analysis.txt`](analysis.txt), fixed seeds, no platform-dependent math):

- Flip one bit of a 64-byte message and on average 127.990 of 256 output bits change (128 expected).
- Over 16384 pairs (input bit, output bit) of the hash, each flips between 48.0% and 52.0% of the time in 10000 trials. A plain random number generator gives the same spread.
- The permutation reaches full diffusion after 2 rounds. It runs 14.
- 32-bit pieces of the hash collide as often as chance predicts.

A plain random number generator with no security passes the same statistics. They can show that something is broken. They cannot show that it is safe.

---

## What was wrong before

Version 0.1 (commit `4f71e0a`) had 87 passing tests and claimed more than it proved. An audit found these faults, and [`tests/regression.rs`](tests/regression.rs) keeps an attack for each of the first five. Every attack also runs against a copy of the old code, where it still works.

1. Two different intents could give the same keystream. Add 1 to a byte and take 1 from the byte 32 places later.
2. The "homomorphism" `veil(x) = x + k` was not one, and its proof hid the difference.
3. The Hadamard gate was wrong on almost every state. It still satisfied `H² = I`, so that law alone would not have caught it. `HXH = Z` does.
4. The key forge ignored the purpose and every seed byte after the length of the key.
5. The hash used floating point, and gave other digests with another math library.
6. The playground ran its own JavaScript hash and cipher, not these.
7. The texts said that |+⟩ and |−⟩ differ in global phase. It is relative phase, and that is why it can be observed.

The published crate [intent-cipher](https://crates.io/crates/intent-cipher) has fault 1 up to version 0.2.0.

---

## Project structure

```
src/
  athanor.rs             # the sponge: permutation, padding, domains
  principles/            # one file per principle, laws at the top
  composition/
    hermetic_hash.rs     # the hash
    magnum_opus.rs       # the cipher
  bin/principles.rs      # demo
  bin/purify.rs          # analysis
  wasm.rs                # bindings for the playground
tests/
  laws.rs                # every law, with impostors
  cipher.rs              # what the cipher promises, and what it does not
  regression.rs          # the attacks on version 0.1
  kat.rs, kat.txt        # known answers
  reference.py           # separate implementation that wrote them
docs/                    # the playground (GitHub Pages)
playground/              # scripts that build and check docs/hermetic.js
```

---

## Limits

- **No cryptanalysis.** Nobody has looked for differential, linear, rotational or algebraic attacks on this permutation. The mixing function is well studied inside BLAKE2b. This use of it is not.
- **Statistics are not security.** See above.
- **No constant-time claim.** The engine has no secret-dependent branches or table lookups in its source. Nobody has measured the compiled code.
- **No forward secrecy.** The permutation can be run backwards. Whoever sees the full state of the cipher can recover the earlier keystream.
- **Lengths are visible,** as in any stream cipher.

---

## Related work

- Homomorphic encryption: [Paillier (1999)](https://doi.org/10.1007/3-540-48910-X_16) for addition, [Gentry (2009)](https://doi.org/10.1145/1536414.1536440) for any computation.
- Encryption bound to a policy or a function: [Sahai and Waters (2005)](https://doi.org/10.1007/11426639_27); [Boneh, Sahai and Waters (2011)](https://doi.org/10.1007/978-3-642-19571-6_16).
- Sponges: [Bertoni, Daemen, Peeters and Van Assche (2008)](https://doi.org/10.1007/978-3-540-78967-3_11).

We do not know of earlier work that writes the seven principles as traits with laws. We may have missed some.

---

## Genesis

This framework was built in a single 46-day session with an AI collaborator, by an author with no programming experience at the start. The process is the subject of **[Opus](https://github.com/Jc-asastu/opus)**, a six-chapter account of the collaboration. The first night is told in [Genesis](GENESIS.md).

---

## Roadmap

- [x] Seven principles as traits with laws, tested on random cases
- [x] Hash and cipher on integers only
- [x] Reproducible analysis and known answers
- [x] Playground that runs the real code
- [ ] Cryptanalysis by somebody else: differential, linear, rotational
- [ ] Paper for a philosophy-of-computing or interdisciplinary venue
- [ ] Python bindings

---

## License

MIT

---

## Author and body of work

Juan Cruz Maisu, `juancmaisu@outlook.com`, [github.com/Jc-asastu](https://github.com/Jc-asastu). Independent researcher, Buenos Aires, Argentina.

Currently in a self-directed musical phase, building instruments (see [ÉTER PRISMA](https://github.com/Jc-asastu/eter-prisma), a spectral dispersion VST3/CLAP plugin) alongside darkpsy production, while research continues in parallel:

- [Hermetic Computing](https://github.com/Jc-asastu/kybalion): this repository
- [Opus](https://github.com/Jc-asastu/opus): the collaboration story behind it
- [Proof of Context (papers)](https://github.com/Jc-asastu/proof-of-context): v0.6 framework + v0.1 applied to verifiable inference
- [Proof of Context reference implementation](https://github.com/Jc-asastu/proof-of-context-impl): Rust crate
- [intent-cipher](https://crates.io/crates/intent-cipher): the cipher as a published crate

---

*"The lips of wisdom are closed, except to the ears of Understanding."*
*The Kybalion*
