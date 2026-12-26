// ============================================================================
// PURIFICATION — measurements of the hash and the cipher
//
//   cargo run --release --bin purify > analysis.txt
//
// Statistics go to standard output. They use fixed seeds and no functions that
// vary between math libraries, so the output is the same on every machine and
// analysis.txt is committed. Speed depends on the machine and goes to standard
// error.
//
// Every test also runs on SplitMix64, a plain random number generator, as a
// control. "Looks random here" is all these tests can say. SplitMix64 passes them
// too, and it has no security at all.
// ============================================================================

use hermetic::athanor::{ferment, State, ROUNDS};
use hermetic::composition::hermetic_hash::{bits_changed, hermetic_hash};
use hermetic::composition::magnum_opus::{encipher, MagnumOpus, NONCE_LEN};
use std::time::Instant;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn fill(&mut self, bytes: &mut [u8]) {
        for chunk in bytes.chunks_mut(8) {
            chunk.copy_from_slice(&self.next().to_le_bytes()[..chunk.len()]);
        }
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        let mut out = vec![0; n];
        self.fill(&mut out);
        out
    }

    fn stone(&mut self) -> [u8; 32] {
        let mut out = [0; 32];
        self.fill(&mut out);
        out
    }
}

/// The first keystream block under a key, intent and nonce cut from one input.
/// 8 bytes of key, 8 of intent and the nonce: 320 bits.
const CIPHER_INPUT: usize = 16 + NONCE_LEN;

fn keystream_block(input: &[u8]) -> [u8; 32] {
    let nonce = input[16..].try_into().unwrap();
    encipher(&input[..8], &input[8..16], nonce, &[0; 32])
        .try_into()
        .unwrap()
}

fn main() {
    println!("HERMETIC COMPUTING — analysis");
    println!("cargo run --release --bin purify > analysis.txt\n");
    println!("z is the distance from the expected value in standard deviations.");
    println!("\"control\" is the same test on SplitMix64.\n");
    avalanche();
    strict_avalanche();
    bias();
    chi_squared();
    collisions();
    rounds();
    speed();
}

// ============================================================================

fn avalanche() {
    println!("1. AVALANCHE");
    println!("   Flip one random input bit. How many of the 256 output bits change?");
    println!("   Expected: mean 128, standard deviation 8.\n");
    println!("   {:<22}{:>9}{:>8}{:>6}{:>6}", "", "mean", "sd", "min", "max");
    const TRIALS: usize = 100_000;
    let row = |name: &str, length: usize, f: &mut dyn FnMut(&[u8]) -> [u8; 32]| {
        let mut r = Random(length as u64);
        let counts: Vec<u32> = (0..TRIALS)
            .map(|_| {
                let mut input = r.bytes(length);
                let before = f(&input);
                let bit = r.next() as usize % (8 * length);
                input[bit / 8] ^= 1 << (bit % 8);
                bits_changed(&before, &f(&input))
            })
            .collect();
        let mean = counts.iter().sum::<u32>() as f64 / TRIALS as f64;
        let variance = counts
            .iter()
            .map(|&c| (c as f64 - mean) * (c as f64 - mean))
            .sum::<f64>()
            / TRIALS as f64;
        let (min, max) = (counts.iter().min().unwrap(), counts.iter().max().unwrap());
        println!("   {name:<22}{mean:>9.3}{:>8.3}{min:>6}{max:>6}", variance.sqrt());
    };
    for length in [1, 8, 64, 1024] {
        row(&format!("hash, {length} bytes"), length, &mut hermetic_hash);
    }
    row("cipher, 40 bytes", CIPHER_INPUT, &mut keystream_block);
    let mut control = Random(99);
    row("control", 8, &mut |_| control.stone());
    println!("   {TRIALS} trials per row. Cipher: key, intent and nonce in, keystream out.");
    println!("   One byte has only 1024 different flips, so that row repeats itself.\n");
}

fn strict_avalanche() {
    println!("2. STRICT AVALANCHE CRITERION");
    println!("   For each pair (input bit, output bit): how often does flipping the first");
    println!("   change the second? The criterion asks for 1/2 on every pair, not on average.\n");
    println!(
        "   {:<22}{:>9}{:>9}{:>9}{:>9}{:>9}",
        "", "pairs", "lowest", "highest", "max |z|", "mean z^2"
    );
    const TRIALS: usize = 10_000;
    let row = |name: &str, length: usize, f: &mut dyn FnMut(&[u8]) -> [u8; 32]| {
        let mut r = Random(1000 + length as u64);
        let mut flips = vec![[0u32; 256]; 8 * length];
        for _ in 0..TRIALS {
            let mut input = r.bytes(length);
            let before = f(&input);
            for (bit, row) in flips.iter_mut().enumerate() {
                input[bit / 8] ^= 1 << (bit % 8);
                let after = f(&input);
                input[bit / 8] ^= 1 << (bit % 8);
                for (out, count) in row.iter_mut().enumerate() {
                    *count += ((before[out / 8] ^ after[out / 8]) >> (out % 8) & 1) as u32;
                }
            }
        }
        let cells = flips.concat();
        let (low, high) = (cells.iter().min().unwrap(), cells.iter().max().unwrap());
        let z = |&c: &u32| (c as f64 - TRIALS as f64 / 2.0) / (TRIALS as f64 / 4.0).sqrt();
        println!(
            "   {name:<22}{:>9}{:>9.4}{:>9.4}{:>9.2}{:>9.3}",
            cells.len(),
            *low as f64 / TRIALS as f64,
            *high as f64 / TRIALS as f64,
            z(high).max(-z(low)),
            cells.iter().map(|c| z(c) * z(c)).sum::<f64>() / cells.len() as f64
        );
    };
    row("hash, 8 bytes", 8, &mut hermetic_hash);
    let mut control = Random(98);
    row("control, 8 bytes", 8, &mut |_| control.stone());
    row("cipher, 40 bytes", CIPHER_INPUT, &mut keystream_block);
    row("control, 40 bytes", CIPHER_INPUT, &mut |_| control.stone());
    println!("   {TRIALS} trials per pair. Expected mean z^2: 1.\n");
}

fn bias() {
    println!("3. BIAS PER OUTPUT BIT");
    println!("   Hash the numbers 0 to 999999. Each output bit should be 1 half of the time.\n");
    const COUNT: u64 = 1_000_000;
    let row = |name: &str, f: &mut dyn FnMut(u64) -> [u8; 32]| {
        let mut ones = [0u32; 256];
        for i in 0..COUNT {
            let stone = f(i);
            for (bit, count) in ones.iter_mut().enumerate() {
                *count += (stone[bit / 8] >> (bit % 8) & 1) as u32;
            }
        }
        let worst = ones
            .iter()
            .map(|&c| (c as f64 - COUNT as f64 / 2.0).abs())
            .fold(0.0, f64::max);
        println!(
            "   {name:<12}worst of 256 bits: {:.5} away from 0.5, |z| = {:.2}",
            worst / COUNT as f64,
            worst / (COUNT as f64 / 4.0).sqrt()
        );
    };
    row("hash", &mut |i| hermetic_hash(&i.to_le_bytes()));
    let mut control = Random(97);
    row("control", &mut |_| control.stone());
    println!();
}

/// Counts of bytes and of byte pairs, without overlap.
struct Histogram {
    bytes: Vec<u64>,
    pairs: Vec<u64>,
}

impl Histogram {
    fn new() -> Self {
        Self {
            bytes: vec![0; 256],
            pairs: vec![0; 65536],
        }
    }

    fn add(&mut self, data: &[u8]) {
        for pair in data.as_chunks::<2>().0 {
            self.bytes[pair[0] as usize] += 1;
            self.bytes[pair[1] as usize] += 1;
            self.pairs[pair[0] as usize * 256 + pair[1] as usize] += 1;
        }
    }

    fn print(&self, name: &str) {
        let test = |counts: &[u64]| {
            let expected = counts.iter().sum::<u64>() as f64 / counts.len() as f64;
            let square = |&c: &u64| (c as f64 - expected) * (c as f64 - expected) / expected;
            let chi2 = counts.iter().map(square).sum::<f64>();
            let freedom = counts.len() as f64 - 1.0;
            (chi2, (chi2 - freedom) / (2.0 * freedom).sqrt())
        };
        let ((b, zb), (p, zp)) = (test(&self.bytes), test(&self.pairs));
        println!("   {name:<34}{b:>9.1}{zb:>7.2}{p:>11.1}{zp:>7.2}");
    }
}

fn chi_squared() {
    println!("4. CHI-SQUARED OF BYTES AND PAIRS");
    println!("   Expected: 255 for bytes, 65535 for pairs. 64 MiB per row.\n");
    println!("   {:<34}{:>9}{:>7}{:>11}{:>7}", "", "bytes", "z", "pairs", "z");
    const SIZE: usize = 1 << 26;

    let mut h = Histogram::new();
    for i in 0..SIZE as u64 / 32 {
        h.add(&hermetic_hash(&i.to_le_bytes()));
    }
    h.print("hash of 0, 1, 2, ...");

    let mut h = Histogram::new();
    let mut between = Histogram::new();
    let mut opus = MagnumOpus::new(b"key", b"intent", &[0; NONCE_LEN]);
    let mut last = vec![0; 64];
    for i in 0..SIZE / 64 {
        let block = opus.encipher(&[0; 64]);
        h.add(&block);
        if i > 0 {
            let change: Vec<u8> = block.iter().zip(&last).map(|(a, b)| a ^ b).collect();
            between.add(&change);
        }
        last = block;
    }
    h.print("one long keystream");
    between.print("each block XOR the one before");

    let mut h = Histogram::new();
    for i in 0..SIZE as u64 / 64 {
        let mut nonce = [0; NONCE_LEN];
        nonce[..8].copy_from_slice(&i.to_le_bytes());
        h.add(&encipher(b"key", b"intent", &nonce, &[0; 64]));
    }
    h.print("first block of nonces 0, 1, 2, ...");

    let mut h = Histogram::new();
    let mut control = Random(96);
    for _ in 0..SIZE / 32 {
        h.add(&control.stone());
    }
    h.print("control");
    println!();
}

fn collisions() {
    println!("5. COLLISIONS OF A SHORTENED HASH");
    println!("   Cut each digest into eight 32-bit pieces and count repeated values among");
    println!("   2^20 inputs, piece by piece. By the birthday bound n^2/2 / 2^32 = 128 pairs");
    println!("   are expected per piece, 1024 in all, standard deviation 32.\n");
    const COUNT: u64 = 1 << 20;
    let row = |name: &str, f: &mut dyn FnMut(u64) -> [u8; 32]| {
        let stones: Vec<[u8; 32]> = (0..COUNT).map(f).collect();
        let found: Vec<u64> = (0..8)
            .map(|piece| {
                let cut = |s: &[u8; 32]| u32::from_le_bytes(s[4 * piece..4 * piece + 4].try_into().unwrap());
                let mut values: Vec<u32> = stones.iter().map(cut).collect();
                values.sort_unstable();
                let runs = values.chunk_by(|a, b| a == b).map(|run| run.len() as u64);
                runs.map(|n| n * (n - 1) / 2).sum()
            })
            .collect();
        let total = found.iter().sum::<u64>();
        println!(
            "   {name:<26}{total:>5}  z = {:>5.2}  {found:?}",
            (total as f64 - 1024.0) / 32.0
        );
    };
    row("0, 1, 2, ...", &mut |i| hermetic_hash(&i.to_le_bytes()));
    // Four bits set out of 32 bytes, chosen by the number: very similar messages.
    row("32 bytes, up to 4 bits set", &mut |i| {
        let mut input = [0u8; 32];
        // 45^4 > 2^20: four digits in base 45, each placing one bit in its own quarter.
        for (quarter, power) in [1, 45, 45 * 45, 45 * 45 * 45].into_iter().enumerate() {
            let bit = 64 * quarter + (i / power % 45) as usize;
            input[bit / 8] |= 1 << (bit % 8);
        }
        hermetic_hash(&input)
    });
    // 4096 lengths by 256 endings.
    row("zeros, then one byte", &mut |i| {
        let mut input = vec![0u8; 1 + (i >> 8) as usize];
        *input.last_mut().unwrap() = i as u8;
        hermetic_hash(&input)
    });
    let mut control = Random(95);
    row("control", &mut |_| control.stone());
    println!();
}

fn rounds() {
    println!("6. DIFFUSION BY NUMBER OF ROUNDS");
    println!("   The permutation alone: 1024 bits in, 1024 bits out. Flip each input bit in");
    println!("   256 random states. \"stuck\" counts pairs (input bit, output bit) that never");
    println!("   changed or always did. \"weakest\" is the input bit that changes fewest output");
    println!("   bits, on average. Expected: 512 changed, about 512 for the weakest, 0 stuck.\n");
    println!(
        "   {:<8}{:>10}{:>10}{:>10}{:>10}{:>10}",
        "rounds", "changed", "weakest", "stuck", "max |z|", "mean z^2"
    );
    const STATES: usize = 256;
    for rounds in 0..=ROUNDS {
        let mut r = Random(6);
        let mut flips = vec![[0u16; 1024]; 1024];
        for _ in 0..STATES {
            let start: State = std::array::from_fn(|_| r.next());
            let mut before = start;
            ferment(&mut before, rounds);
            for (bit, row) in flips.iter_mut().enumerate() {
                let mut after = start;
                after[bit / 64] ^= 1 << (bit % 64);
                ferment(&mut after, rounds);
                for (out, count) in row.iter_mut().enumerate() {
                    *count += ((before[out / 64] ^ after[out / 64]) >> (out % 64) & 1) as u16;
                }
            }
        }
        let changed = |row: &[u16; 1024]| row.iter().map(|&c| c as f64).sum::<f64>() / STATES as f64;
        let mean = flips.iter().map(changed).sum::<f64>() / 1024.0;
        let weakest = flips.iter().map(changed).fold(f64::MAX, f64::min);
        let cells = flips.concat();
        let stuck = cells.iter().filter(|&&c| c == 0 || c as usize == STATES).count();
        let z = |&c: &u16| (c as f64 - STATES as f64 / 2.0) / (STATES as f64 / 4.0).sqrt();
        let worst = cells.iter().map(|c| z(c).abs()).fold(0.0, f64::max);
        let spread = cells.iter().map(|c| z(c) * z(c)).sum::<f64>() / cells.len() as f64;
        println!("   {rounds:<8}{mean:>10.2}{weakest:>10.2}{stuck:>10}{worst:>10.2}{spread:>10.3}");
    }
    println!("\n   Full diffusion says how fast a change spreads. It is not a bound on any attack.");
}

fn speed() {
    let time = |name: &str, bytes: usize, work: &mut dyn FnMut()| {
        // The best of 20 runs: the one with the least interference.
        let best = (0..20)
            .map(|_| {
                let start = Instant::now();
                work();
                start.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min);
        eprintln!("   {name:<28}{:>8.1} MiB/s", bytes as f64 / best / 1048576.0);
    };
    eprintln!("7. SPEED on this machine, one thread, best of 20");
    let mut message = vec![7u8; 1 << 22];
    let mut kept = 0;
    time("hash, 4 MiB", message.len(), &mut || {
        kept ^= hermetic_hash(&message)[0]
    });
    time("hash, 64 bytes", 64 << 14, &mut || {
        for i in 0..1 << 14 {
            kept ^= hermetic_hash(&message[i..i + 64])[0];
        }
    });
    time("cipher, 4 MiB", 1 << 22, &mut || {
        message = encipher(b"key", b"intent", &[0; NONCE_LEN], &message);
    });
    eprintln!("   ({})", kept ^ message[0]);
}
