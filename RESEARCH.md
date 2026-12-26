# Research Notes: Hermetic Principles and Computation

> Working notes behind the [specification](SPECIFICATION.md) and the [paper](paper/hermetic-computing.md). For each principle: the source, the reading, what became a law, what stayed a metaphor, and what we got wrong the first time.

## 1. Method

A **correspondence** here is a likeness between a hermetic idea and a computational one. Likenesses are cheap. Seven vague sentences can be matched to almost anything. So each one gets a question: *what would have to be false for this to fail?*

- If there is an answer, it is written as a **law** and tested on random cases.
- If there is none, it is called a **metaphor**. A metaphor can still teach.
- Each set of laws also meets an **impostor**: an object that looks right and breaks a law. If the impostor passes, the law says nothing.

What we do not claim: that hermetic authors knew any of this, that the likeness explains anything about nature, or that our hash and cipher are secure.

Everything below can be run. `cargo test --test laws` checks the laws, `cargo test --test regression` the old faults, `cargo run --release --bin purify` the numbers.

## 2. The source

The list of seven principles comes from *The Kybalion*, published in 1908 under the name Three Initiates [1]. The book says that the principles were taught in ancient Egypt. That is the book's own claim. We know of no older text with this list. Philip Deslippe's edition [2] attributes the book to William Walker Atkinson, an American author of the New Thought movement.

"As above, so below; as below, so above" is the Kybalion's wording. The Emerald Tablet, known from medieval Arabic texts [3], has a sentence with that sense.

The Kybalion calls the seventh principle Gender. We call it Generation.

All seven statements are quoted from chapter II, checked against the [Project Gutenberg text](https://www.gutenberg.org/ebooks/14209).

## 3. Correspondence and homomorphism

**Law.** A homomorphism keeps an operation: `f(x · y) = f(x) + f(y)`. This is a fair reading of "as above, so below", and it can fail.

**What we got wrong.** Version 0.1 used `veil(x) = x + k` as its homomorphism. It is not one: `veil(3) + veil(5) = 8 + 2k` and `veil(8) = 8 + k`. The demonstration subtracted `2k` at the end and did not mention it. The code now multiplies by k modulo 2^64, which keeps addition for every k, and can be undone exactly when k is odd.

**Two properties, not one.** Keeping structure and having a way back are independent. The shift has a way back and keeps no structure. Gematria keeps structure and has no way back.

**Not encryption.** Homomorphic encryption is a cipher whose decryption undoes operations made on ciphertexts. Paillier's does it for addition [4], Gentry's for any computation [5]. A bare homomorphism hides nothing: one known pair is enough to find k.

## 4. Gematria

**Law.** Joining two words adds their values. Gematria is a homomorphism from words to numbers.

**What we got wrong.** We called it a hash with preimage resistance. Many words share a value, so nobody can say which word was meant. But finding *some* word with a given value takes no effort, and every anagram is a collision. A cryptographic hash is hard to invert. Gematria is only many-to-one.

## 5. Vibration and the Fourier transform

**Law.** The number-theoretic transform is a Fourier transform over a finite field [6]. It is exact, so "there and back", linearity and the convolution theorem are equalities and not approximations. The floating-point transform stays as a view to look at.

**What we got wrong.** The old notes told this story: with half of the frequency bins, "Hermes" came back with its letters in another order, `[72,115,101,109,114,101]`, and so *the full spectrum is needed*. Both the diagnosis and the lesson were wrong. That output is the word read backwards in time, which is what a wrong sign in the inverse transform does. And for real data half of the bins are enough, because the other half are their mirror image (law V5, tested).

**Metaphor.** Resonance. The test for "resonant" ratios accepts 73% of the ratios between 1 and 2.

## 6. Polarity and the qubit

**Law.** The gates and measurements of a real qubit, with complex amplitudes.

**What we got wrong.** The old Hadamard gate was wrong on almost every state (`attack_3` in the regression tests). For its general case it used a reflection that no gate performs. The tests only tried |0⟩ and |+⟩. That reflection is its own inverse, so `H H = I` held on every state. `H X H = Z` did not.

**Relative, not global.** |+⟩ and |−⟩ give the same odds when measured. We wrote that they differ in *global* phase. Global phase cannot be observed by any experiment, so if that were true they would be the same state. They differ in *relative* phase, and one Hadamard gate turns that into a certain difference: 0 for one, 1 for the other.

So the scale from pole to pole is not the whole qubit. The useful picture is the Bloch sphere, which goes back to a geometrical description of two-level systems [7]: polarity is the height, phase is the direction around the axis, and `H X H = Z` says that each is the other one seen from the side.

**Solve et Coagula.** `H H = I`: the same act dissolves and restores. That is true of every involution, including XOR with a keystream.

## 7. Rhythm

**Law.** Exact return, equal swings, and finding the least period of a sequence.

**What we got wrong.** `tick()` returned the amplitude and not the state. `detect_period` could return a multiple of the period. A period of zero was accepted.

**Metaphors.** Two that we used to present as more:

- *Neutralizing the pendulum* and constant-time code. Kocher showed that the time of an operation can reveal a secret [8], and constant-time code removes that variation. The likeness is real and we test nothing about it. The old notes cited the wrong paper here.
- *Finding the period* and Shor's algorithm [9]. Both look for a period. Ours reads the whole sequence. Shor's works where the sequence is far too long to be read, and that is all of its value.

## 8. Causality

**Law.** Each event has an id computed from its value, its description, its plane, its depth and the ids of its causes. Change anything and the chain does not load.

**What we got wrong.** The old id was a 64-bit FNV hash of the description. It did not include the value: 1 and 1000000 with the same description had the same id. `trace` followed only the first cause. And we compared this with a blockchain.

**What is still missing next to a blockchain.** Bitcoin [10] adds proof of work and a rule to choose between chains, so that nobody can rewrite history alone. Here, whoever holds the chain can rewrite all of it. Publishing the root is the only defence.

**Chance.** The Kybalion says that chance is a name for law not recognized. Bell showed that no theory of local hidden causes can give all the predictions of quantum mechanics [11]. Our old code comment said that measuring one entangled particle "causes" the other result. It does not: the results are correlated, and no signal passes.

## 9. Generation

**Law.** One force proposes, another decides, and the second invents nothing. Deriving a private key works like this: expand a seed, reject what is out of range, take the first that fits.

**What we got wrong.** The old forge ignored the purpose of the key. Each byte of the key depended on one byte of the seed, so a longer seed was thrown away. And it chose the "best" of 16 candidates by how varied their bytes were. That makes keys worse: a random 32-byte key repeats some byte 87% of the time, 1 − (256·255·…·225)/256³², and the choice went against those. A selection that is not needed for correctness gives information away.

**Emergence.** 2 + 2 = 4, and 4 is a perfect square while 2 is not. By our definition that is emergence. The definition depends on a list of properties that we wrote. We keep it as an exercise.

## 10. The hash and the cipher

The design is explained in [INTEGER-REWORK.md](INTEGER-REWORK.md). The results are in [`analysis.txt`](analysis.txt).

**What the old numbers meant.** The avalanche ratio of 0.5001 was an average, and the old paper said that it satisfied the strict avalanche criterion. That criterion [12] is about each pair of an input bit and an output bit. An average can be perfect while single pairs are stuck. The analysis now measures the whole matrix, and next to every result shows the same test on a plain random number generator. The old hash passed the averages, and the old cipher gave the same keystream for different intents all the while. Statistics did not find that. Reading the code did.

**On the word intent.** The cipher takes a key, an intent and a nonce. The intent is key material with a readable name. Encryption that enforces a policy or a function with a proof exists [13, 14], and it is a different thing.

## 11. Open questions

1. **Does the permutation resist real attacks?** Unknown. Rotational and differential analysis with few rounds is the place to start.
2. **Is there an eighth?** We have laws because we looked for readings that have them. Someone else could read the same seven sentences in another way and get other laws. How many readings pass the test in section 1? If the answer is "many", the principles are flexible. If it is "few", that is more interesting.
3. **Why do the readings feel natural?** Perhaps because maps, cycles, opposites and causes are basic ways of thinking, and both the Kybalion and computer science use them. Nothing here decides it.

## 12. References

Each entry was checked against its source: the publisher's record for papers, the text itself for the Kybalion, the RFC and the Bitcoin paper.

1. Three Initiates. *The Kybalion.* Yogi Publication Society, 1908. [Text at Project Gutenberg](https://www.gutenberg.org/ebooks/14209) (1912 printing).
2. W. W. Atkinson. *The Kybalion: The Definitive Edition.* Edited and introduced by Philip Deslippe. Tarcher/Penguin, 2011. ISBN 978-1-58542-874-8.
3. E. J. Holmyard. "The Emerald Table." *Nature* 112, 525–526, 1923. [doi:10.1038/112525a0](https://doi.org/10.1038/112525a0)
4. P. Paillier. "Public-Key Cryptosystems Based on Composite Degree Residuosity Classes." *EUROCRYPT '99*, 223–238, 1999. [doi:10.1007/3-540-48910-X_16](https://doi.org/10.1007/3-540-48910-X_16)
5. C. Gentry. "Fully Homomorphic Encryption Using Ideal Lattices." *STOC '09*, 169–178, 2009. [doi:10.1145/1536414.1536440](https://doi.org/10.1145/1536414.1536440)
6. J. M. Pollard. "The Fast Fourier Transform in a Finite Field." *Mathematics of Computation* 25(114), 365–374, 1971. [doi:10.1090/S0025-5718-1971-0301966-0](https://doi.org/10.1090/S0025-5718-1971-0301966-0)
7. R. P. Feynman, F. L. Vernon, R. W. Hellwarth. "Geometrical Representation of the Schrödinger Equation for Solving Maser Problems." *Journal of Applied Physics* 28(1), 49–52, 1957. [doi:10.1063/1.1722572](https://doi.org/10.1063/1.1722572)
8. P. C. Kocher. "Timing Attacks on Implementations of Diffie-Hellman, RSA, DSS, and Other Systems." *CRYPTO '96*, 104–113, 1996. [doi:10.1007/3-540-68697-5_9](https://doi.org/10.1007/3-540-68697-5_9)
9. P. W. Shor. "Polynomial-Time Algorithms for Prime Factorization and Discrete Logarithms on a Quantum Computer." *SIAM Journal on Computing* 26(5), 1484–1509, 1997. [doi:10.1137/S0097539795293172](https://doi.org/10.1137/S0097539795293172)
10. S. Nakamoto. "Bitcoin: A Peer-to-Peer Electronic Cash System." 2008. [bitcoin.org/bitcoin.pdf](https://bitcoin.org/bitcoin.pdf)
11. J. S. Bell. "On the Einstein Podolsky Rosen Paradox." *Physics Physique Fizika* 1(3), 195–200, 1964. [doi:10.1103/PhysicsPhysiqueFizika.1.195](https://doi.org/10.1103/PhysicsPhysiqueFizika.1.195)
12. A. F. Webster, S. E. Tavares. "On the Design of S-Boxes." *CRYPTO '85*, 523–534, 1986. [doi:10.1007/3-540-39799-X_41](https://doi.org/10.1007/3-540-39799-X_41)
13. A. Sahai, B. Waters. "Fuzzy Identity-Based Encryption." *EUROCRYPT 2005*, 457–473, 2005. [doi:10.1007/11426639_27](https://doi.org/10.1007/11426639_27)
14. D. Boneh, A. Sahai, B. Waters. "Functional Encryption: Definitions and Challenges." *TCC 2011*, 253–273, 2011. [doi:10.1007/978-3-642-19571-6_16](https://doi.org/10.1007/978-3-642-19571-6_16)
