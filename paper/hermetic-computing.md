# Hermetic Computing: Reading the Seven Hermetic Principles as Types with Laws

Juan Cruz Maisu, Independent Researcher, Buenos Aires, Argentina

April 2026, revised December 2026

*Generated from `body.tex` by `build.py`. The same text as the [PDF](hermetic-computing.pdf).*

## Abstract

The Kybalion (1908) lists seven hermetic principles: Mentalism, Correspondence, Vibration, Polarity, Rhythm, Cause and Effect, and Gender, which we call Generation. It is easy to say that each one resembles something in computer science. It is also cheap, because a vague sentence resembles many things. We propose a stricter reading. Each principle becomes a Rust trait together with *laws*: statements that a wrong implementation breaks. Property tests check each law on thousands of random cases, and for each principle we exhibit an *impostor*, an object that looks right and breaks a law, to show that the test can fail. Where a likeness carries no law we call it a metaphor. Correspondence yields homomorphisms, with a condition for the way back. Vibration yields an exact Fourier transform over a finite field. Polarity yields a qubit whose global phase is invisible and whose relative phase is not. Causality yields a ledger that refuses altered events. As two compositions we describe a hash function and a stream cipher that share one integer-only sponge and keep the vocabulary of the seven alchemical stages. Neither has been cryptanalysed, and we claim no security for them. We also report how the first version of this work failed: five attacks, now permanent tests, on code whose 87 example-based tests all passed. The contribution is a method for reading, and not cryptography.

## 1. Introduction

### Thesis

The Kybalion \[1\] presents seven principles in one sentence each. “As above, so below.” “Nothing rests; everything moves; everything vibrates.” A programmer who reads them will soon see homomorphisms, Fourier transforms and qubits. The likenesses are pleasant, and they prove nothing: sentences this open can be matched with almost anything.

We ask what is left if every likeness has to be able to fail. For each principle we look for a reading with *laws*, statements that are false for a wrong implementation. We write the principle as a Rust trait, state the laws next to it, and let a program search for counterexamples. What cannot be tested this way is called a metaphor. A metaphor may still help to teach.

### Background

The Kybalion was published in 1908 under the name Three Initiates. It says that its principles were taught in ancient Egypt. That is the claim of the book, and we know of no older text with this list of seven. Philip Deslippe’s edition attributes it to William Walker Atkinson \[2\]. The maxim “As above, so below; as below, so above” is the Kybalion’s wording for a sentence of the Emerald Tablet, a text known from medieval Arabic sources \[3\]. We use the 1908 list because it is short and explicit, and we take no position on its history or its truth.

### Related work

Homomorphic encryption exists for addition \[4\] and for arbitrary computation \[5\]. Encryption that is bound to a policy or to a function, with definitions and proofs, exists as attribute-based \[6\] and functional \[7\] encryption. Our cipher takes a string called an *intent*, and it does not belong with them (Section 5). We do not know of earlier work that writes the seven principles as types with testable laws. We may have missed some.

### Contributions

1.  A method that separates laws from metaphors in an interpretive reading, with impostors as evidence that the laws say something (Section 2).

2.  Seven traits with their laws, implemented and tested (Section 3).

3.  Two compositions, a hash and a stream cipher, on integers only, with reproducible measurements (Sections 4 to 6).

4.  An account of how the first version failed while all its tests passed (Section 7).

None of the mathematics is new and none of the cryptography should be used.

## 2. Method

A **law** is an equation or a condition over all values of a type, with its exceptions stated. It is checked with property-based tests: a generator produces random values, some of them chosen to be awkward, and the test looks for one that breaks the law. Most laws here run on 4096 cases each time. This finds counterexamples. It does not prove that there are none.

An **impostor** is an implementation that has the right types, looks like the principle, and breaks a law. Each principle has one in the test suite. If the test does not reject the impostor, the law is empty.

A **metaphor** is a likeness for which we found no such statement. We name them as metaphors, in the code and here.

Some laws are trivial. For example, $`\mathrm{create} = \mathrm{form} \circ \mathrm{generate}`$ holds because it is the default method. We mark those too.

## 3. The Seven Principles

The quotations are from chapter II of the Kybalion.

### Mentalism

*“THE ALL IS MIND; The Universe is Mental.”*

We read this as: a value is what can be written down and read back. The essence of a value $`x`$ is a byte string $`e(x)`$, and a partial function $`d`$ reads it.
``` math
\begin{align}
  d(e(x)) &= x, \quad\text{(M1)} \\
  d(b) = x &\;\Rightarrow\; e(x) = b. \quad\text{(M2)}
\end{align}
```
Together they say that $`e`$ is one-to-one, so a hash of the essence commits to the value. M1 excludes NaN, which is refused, and nesting deeper than 64 levels. For byte strings both laws are trivial. The impostor glues the parts of a list together without their lengths, so that `["ab"]` and `["a","b"]` become equal.

*Metaphor:* the three planes, Physical, Mental and Spiritual. They are labels, and nothing is computed from them.

### Correspondence

*“As above, so below; as below, so above.”*

We read this as a homomorphism, a map $`h`$ that keeps an operation:
``` math
\begin{equation}
  h(x \cdot y) = h(x) * h(y). \quad\text{(C1)}
\end{equation}
```
The way back is a separate law, $`h^{-1}(h(x)) = x`$ (C2), which holds for some correspondences and not for others.

The *veil* is $`h_k(x) = kx \bmod 2^{64}`$. It satisfies C1 for every $`k`$, by distributivity. It can be undone exactly when $`k`$ is odd, because these are the invertible elements modulo $`2^{64}`$. If $`2^t`$ is the largest power of two that divides $`k \neq 0`$, each image is shared by $`2^t`$ values. This number is the size of the kernel, and it gives a precise sense to the “gap” between planes.

Hebrew gematria maps a word to the sum of the values of its letters. Joining words adds their values, so it is a homomorphism from strings to numbers. It has no way back. That does not make it a one-way function: a word with a given value can be written at once by taking the largest letters first.

The impostor is the shift $`x \mapsto x + k`$. It has a way back and does not keep addition: $`(a+k)+(b+k) \neq (a+b)+k`$ unless $`k=0`$. Our first version used it as its example of a homomorphism.

A homomorphism is not homomorphic encryption. The veil hides nothing, since one pair $`(x, kx)`$ with $`x`$ odd reveals $`k`$.

### Vibration

*“Nothing rests; everything moves; everything vibrates.”*

We read this as: a sequence can be described by its values or by its frequencies. The number-theoretic transform \[8\] is a Fourier transform over the integers modulo a prime. We use $`p = 2^{64} - 2^{32} + 1`$ and a root of unity $`\omega`$ of order $`n`$, for any $`n`$ that divides $`p-1`$:
``` math
\begin{equation}
  F(a)_k = \sum_{i=0}^{n-1} a_i\, \omega^{ik} \bmod p .
\end{equation}
```
It is exact, so its laws are equalities: $`F^{-1}(F(a)) = a`$ (V1), $`F`$ is linear (V2), and $`F(a \circledast b) = F(a) \cdot F(b)`$ (V3), where $`\circledast`$ is cyclic convolution. V3 is again a homomorphism. The impostor evaluates the same sums with a number that is not a root of unity.

The usual discrete Fourier transform, in floating point, remains as a view that can be plotted. For real data the bins from $`0`$ to $`n/2`$ determine the others by conjugate symmetry, and half of the spectrum is enough to rebuild the data.

*Metaphor:* resonance and harmony between frequencies.

### Polarity

*“Everything is Dual; everything has poles; \[…\] opposites are identical in nature, but different in degree.”*

We read this as a scale between two poles, with a position in $`[0,1]`$. Moves along it add up until a pole is hit, and what is pushed past a pole is lost.

The richer instance is the qubit $`\alpha|0\rangle + \beta|1\rangle`$, with complex amplitudes and $`|\alpha|^2 + |\beta|^2 = 1`$. The laws are textbook quantum mechanics. Gates keep the norm. $`H^2 = I`$, which is the alchemical *Solve et Coagula*: the same act dissolves and restores. $`HXH = Z`$. A global phase $`e^{it}|\psi\rangle`$ changes no probability, whatever gates follow. A *relative* phase does. The states $`|+\rangle`$ and $`|-\rangle`$ give 0 and 1 with equal odds, and after one Hadamard gate they give 0 and 1 with certainty.

So the scale is not the whole qubit. On the sphere that represents its states \[9\], polarity is the height and phase is the direction around the axis. $`HXH = Z`$ says that each looks like the other from the side. The impostor is a reflection of that sphere. It swaps the poles as $`X`$ does, and no gate can perform it.

### Rhythm

*“Everything flows, out and in; \[…\] the measure of the swing to the right is the measure of the swing to the left; rhythm compensates.”*

We read this as exact return after a period (R1), equal and opposite swings half a period apart (R2), a compensating push that cancels the swing (R3), and the problem of finding a hidden period (R4). The first three are facts about the sine function. The fourth has content: the detector must return the *least* period of any sequence that repeats at least twice. The impostor is a swing that loses 1% per step.

*Metaphors:* two that are often drawn and that we do not test. The master who “neutralizes” the pendulum resembles constant-time code, which removes the variation that timing attacks observe \[10\]. We do not measure execution time. Finding a period resembles Shor’s algorithm \[11\]. Ours reads the whole sequence. Shor’s works where the sequence is far too long to read, which is its entire value.

### Cause and Effect

*“Every Cause has its Effect; every Effect has its Cause; everything happens according to Law.”*

We read this as provenance. Each event has an id, a hash of its value, description, plane, depth and the ids of its causes. Changing any of them changes the id (K1). A chain refuses an effect whose causes it does not hold (K2) and does not load if any event was altered (K3). Tracing an event returns all of its ancestors, through every cause (K4). One root commits to the whole chain in order (K5). K1, K3 and K5 hold as long as nobody finds collisions in the hash. The impostor is an id made from the description alone.

The likeness with a blockchain stops there. Bitcoin \[12\] adds proof of work and a rule for choosing among histories. Here, whoever holds the chain can write a new consistent one, so the root has to be published elsewhere. And an id covers the words of a description, not their truth.

The Kybalion adds that chance is “but a name for Law not recognized”. This is not a law in our sense, and physics limits it: no theory of local hidden causes reproduces all the predictions of quantum mechanics \[13\].

### Generation

*“Gender is in everything; everything has its Masculine and Feminine Principles.”*

We read this as two forces: one proposes, the other decides.
``` math
\begin{equation}
  \mathrm{create}(s) = \mathrm{form}(\mathrm{generate}(s)) \quad\text{(G1)}
\end{equation}
```
The second force invents nothing: the creation is the first proposal that fits (G2). Deriving a private key works like this. A seed is expanded into candidates, those outside the valid range are rejected, and the first valid one is kept. The laws are that every bit of the seed and of the purpose affects the key (G3), that seed and purpose cannot be confused (G4), and that the key is in range with no bias (G5). The impostor reduces candidates modulo the range, which makes small keys more likely.

Emergence is a definition here, not a law. We say that $`2+2=4`$ “transcends” its parts because 4 is a perfect square and 2 is not. This depends on a list of properties that we wrote.

## 4. The Athanor

The two compositions, the key forge and the causal ids share one engine. The athanor is the alchemist’s furnace. Here it is a sponge \[14\] over a permutation of sixteen 64-bit words made of additions, rotations and XORs.

The mixing function is $`G`$ from BLAKE2b \[15\] without its message words. One round applies it to the four columns of a $`4 \times 4`$ arrangement of the words and then to the four diagonals. Table 1 gives the stages. Before each round, a multiple of a constant is XORed into one word, so that no two rounds are the same map. One firing has 14 rounds. The rate and the capacity are 512 bits each. If the permutation were random, generic attacks would cost about $`2^{256}`$ calls \[14\]. We have no evidence about how far it is from random beyond Section 6.

| **Stage** | **Name** | **Principle** | **What it does** |
|:--:|:---|:---|:---|
| I | Calcination | Mentalism | Pad the message, XOR it into the rate |
| II | Dissolution | Vibration | Mix each column |
| III | Separation | Polarity | Set apart the words that just met |
| IV | Conjunction | Generation | Mix the new neighbours |
| V | Fermentation | Rhythm | Repeat II to IV for 14 rounds, each with its beat |
| VI | Distillation | Correspondence | Fold the rate onto itself |
| VII | Coagulation | Causality | Turn the words into bytes |

Table 1. The seven stages. The names label the steps. They are not the reason why the steps work.

In Table 1 the principles are metaphors, with one exception. Distillation is a homomorphism of XOR, and a test checks it. “Vibration” is the weakest entry: nothing in stage II is a frequency. We kept the vocabulary because it organizes the design, and we say what it does not do. The state also keeps a named part for each principle. After one firing every word depends on every other, so these are names and not separate engines.

Inputs are padded so that padding can always be undone. Each use of the engine (hash, keystream, tag, forge, cause) starts from a different capacity. Lists of inputs are encoded with their number and lengths, so different lists never give the same bytes.

## 5. The Hermetic Hash and the Magnum Opus

The **Hermetic Hash** absorbs a message and gives out 256 bits.

The **Magnum Opus** is a stream cipher. It absorbs a key, an intent and a 24-byte nonce, and its output is XORed with the message. Enciphering and deciphering are the same act. The nonce must be new for each message under the same key and intent, or the keystream repeats. The cipher alone does not notice a changed ciphertext. A second function adds a 256-bit tag over key, intent, nonce and ciphertext, and refuses to open a message that was changed or whose intent is wrong.

The *intent* is a string that says why the message is encrypted. It is key material with a readable name. The cipher does not interpret it, and it does not enforce it: anyone with the key can write any intent. Its one guarantee is that a different intent is a different input. Section 7 shows that the first version did not give even that.

## 6. Measurements

All numbers in this section are printed by one command, with fixed seeds and without functions that vary between platforms:

    cargo run --release --bin purify

Each of these tests also runs on SplitMix64, a small generator with no security, and it passes them. So they can reveal a flaw. They cannot reveal its absence.

| **Measurement** | **Expected** | **Ours** | **Control** |
|:---|---:|---:|---:|
| Avalanche, 64-byte messages (mean bits of 256) | 128 | 127.990 | 128.035 |
| Avalanche, standard deviation | 8 | 7.988 | 7.987 |
| SAC, hash: worst $`\lvert z\rvert`$ over 16384 pairs | — | 4.00 | 4.06 |
| SAC, cipher: worst $`\lvert z\rvert`$ over 81920 pairs | — | 4.74 | 4.28 |
| Bias, worst $`\lvert z\rvert`$ over 256 output bits | — | 3.74 | 2.75 |
| $`\chi^2`$ of bytes, 64 MiB of keystream | 255 | 239.4 | 266.0 |
| $`\chi^2`$ of byte pairs, 64 MiB of keystream | 65535 | 65263.0 | 65891.3 |
| Collisions in 32-bit pieces, $`2^{20}`$ inputs | 1024 | 1000 | 987 |

Table 2. Statistics of the hash and the cipher next to a plain random number generator. The avalanche control uses 8-byte inputs.

The strict avalanche criterion \[16\] asks that *each* output bit change with probability one half when *each* input bit is flipped. An average near one half does not show this. Table 2 gives the worst pair of the whole matrix, in standard deviations, with 10000 trials per pair.

The permutation reaches full diffusion after 2 rounds: from then on, no output bit is indifferent to any input bit, and each input bit changes about 512 of the 1024 output bits. After 1 round, 210184 of the 1048576 pairs are still stuck. The full 14 rounds are seven times what diffusion needs. Diffusion is not a bound on any attack.

The outputs are the same in debug and release builds, in WebAssembly, and in a separate Python program written from the specification. Twenty-five known answers are checked in each.

## 7. How the First Version Failed

The first version of this work, commit `4f71e0a` of the repository, had 87 passing tests and reported an avalanche ratio of 0.5001. An audit then found the following.

1.  **Intents collided.** The cipher added the bytes of the intent into 32 cells. Adding 1 to a byte and taking 1 from the byte 32 places later left the keystream unchanged. So did swapping two sentences of 32 characters.

2.  **The homomorphism was a shift.** The demonstration subtracted the difference at the end and did not say so.

3.  **The Hadamard gate was wrong** on almost every state. The tests had only tried states where it was right.

4.  **The key forge ignored** the purpose of the key, and every byte of the seed beyond the length of the key.

5.  **The hash depended on the platform.** It used floating point, and a second math library gave other digests.

We had also written that $`|+\rangle`$ and $`|-\rangle`$ differ in global phase, that a spectrum needs all its bins, that an average proves the strict avalanche criterion, and that the principles were formulated millennia ago. All four statements are false or unsupported.

The tests did not catch any of this because they were examples, and the author of the code had chosen them. Laws C1 and G3, tested on random values, would have caught the second and the fourth.

The third is more instructive. The wrong gate is its own inverse and keeps the norm, so it satisfies $`H^2 = I`$ on every state. If we had stopped at *Solve et Coagula*, the law we liked best, random tests would have passed too. The gate fails $`HXH = Z`$. One law is not enough, and the elegant one may be the one that does not discriminate.

The five attacks are now tests. Each one also runs on a copy of the old code, where it still succeeds.

This is the best argument we have for the method. The first version was a reading too, and it read well.

## 8. Limitations

- **No cryptanalysis.** Nobody has studied differential, linear, rotational or algebraic attacks on this permutation. $`G`$ is well studied inside BLAKE2b. This use of it is not.

- **No guarantee about time or memory.** The source of the engine has no branches or table lookups that depend on secrets. We did not measure compiled code. The permutation can be inverted, so a captured state reveals the earlier keystream.

- **Random tests are not proofs.** A law that fails on one value in $`2^{64}`$ can pass.

- **We chose the readings.** We looked for readings that have laws, and we found them. Other readings of the same sentences may work as well. This work does not measure how flexible the principles are.

- **One author.** The Rust code, the Python reference and the tests come from the same project. Nobody independent has reproduced them.

For real data, use an audited library.

## 9. Conclusion

The seven principles can be read as traits with laws. Some of the laws are rich, such as those of the homomorphism, the transform and the qubit. Some are simple. Several favourite likenesses turned out to have no law at all, and we call them metaphors. We do not think that this says anything about nature. It says that an interpretive reading can be held to a standard: state what would make it fail, then try to make it fail.

**Reproducibility.** The code, the tests and the analysis are at <https://github.com/Jc-asastu/kybalion>. The playground at <https://jc-asastu.github.io/kybalion/> runs the same Rust code in the browser. The cipher is also published as the crate `intent-cipher`. Its versions up to 0.2.0 have the first fault of Section 7.

## References

1.  Three Initiates. *The Kybalion.* Yogi Publication Society, 1908. Quoted from the text at <https://www.gutenberg.org/ebooks/14209>.

2.  W. W. Atkinson. *The Kybalion: The Definitive Edition.* Edited and introduced by P. Deslippe. Tarcher/Penguin, 2011.

3.  E. J. Holmyard. The Emerald Table. *Nature* 112, 525–526, 1923. [doi:10.1038/112525a0](https://doi.org/10.1038/112525a0).

4.  P. Paillier. Public-key cryptosystems based on composite degree residuosity classes. In *EUROCRYPT ’99*, 223–238, 1999. [doi:10.1007/3-540-48910-X_16](https://doi.org/10.1007/3-540-48910-X_16).

5.  C. Gentry. Fully homomorphic encryption using ideal lattices. In *STOC ’09*, 169–178, 2009. [doi:10.1145/1536414.1536440](https://doi.org/10.1145/1536414.1536440).

6.  A. Sahai and B. Waters. Fuzzy identity-based encryption. In *EUROCRYPT 2005*, 457–473, 2005. [doi:10.1007/11426639_27](https://doi.org/10.1007/11426639_27).

7.  D. Boneh, A. Sahai and B. Waters. Functional encryption: definitions and challenges. In *TCC 2011*, 253–273, 2011. [doi:10.1007/978-3-642-19571-6_16](https://doi.org/10.1007/978-3-642-19571-6_16).

8.  J. M. Pollard. The fast Fourier transform in a finite field. *Mathematics of Computation* 25(114), 365–374, 1971. [doi:10.1090/S0025-5718-1971-0301966-0](https://doi.org/10.1090/S0025-5718-1971-0301966-0).

9.  R. P. Feynman, F. L. Vernon and R. W. Hellwarth. Geometrical representation of the Schrödinger equation for solving maser problems. *Journal of Applied Physics* 28(1), 49–52, 1957. [doi:10.1063/1.1722572](https://doi.org/10.1063/1.1722572).

10. P. C. Kocher. Timing attacks on implementations of Diffie-Hellman, RSA, DSS, and other systems. In *CRYPTO ’96*, 104–113, 1996. [doi:10.1007/3-540-68697-5_9](https://doi.org/10.1007/3-540-68697-5_9).

11. P. W. Shor. Polynomial-time algorithms for prime factorization and discrete logarithms on a quantum computer. *SIAM Journal on Computing* 26(5), 1484–1509, 1997. [doi:10.1137/S0097539795293172](https://doi.org/10.1137/S0097539795293172).

12. S. Nakamoto. Bitcoin: a peer-to-peer electronic cash system. 2008. <https://bitcoin.org/bitcoin.pdf>.

13. J. S. Bell. On the Einstein Podolsky Rosen paradox. *Physics Physique Fizika* 1(3), 195–200, 1964. [doi:10.1103/PhysicsPhysiqueFizika.1.195](https://doi.org/10.1103/PhysicsPhysiqueFizika.1.195).

14. G. Bertoni, J. Daemen, M. Peeters and G. Van Assche. On the indifferentiability of the sponge construction. In *EUROCRYPT 2008*, 181–197, 2008. [doi:10.1007/978-3-540-78967-3_11](https://doi.org/10.1007/978-3-540-78967-3_11).

15. M.-J. Saarinen (ed.) and J.-P. Aumasson. The BLAKE2 cryptographic hash and message authentication code (MAC). RFC 7693, 2015. [doi:10.17487/RFC7693](https://doi.org/10.17487/RFC7693).

16. A. F. Webster and S. E. Tavares. On the design of S-boxes. In *CRYPTO ’85*, 523–534, 1986. [doi:10.1007/3-540-39799-X_41](https://doi.org/10.1007/3-540-39799-X_41).
