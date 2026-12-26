// ============================================================================
// HERMETIC COMPUTING — a walk through the seven principles
//
//   cargo run --bin principles
//
// Everything printed here is computed on the spot. For measurements of the hash
// and the cipher run `cargo run --release --bin purify`.
// ============================================================================

use hermetic::composition::hermetic_hash::{bits_changed, hermetic_hash};
use hermetic::composition::{magnum_opus, to_hex};
use hermetic::principles::causality::{Causal, CausalChain};
use hermetic::principles::correspondence::{
    AdditiveHomomorphism, Correspondence, HebrewGematria, Homomorphism,
};
use hermetic::principles::generation::{Emergent, EmergentNumber, Generation, KeyForge, KeySeed};
use hermetic::principles::mentalism::{Information, Mentalism};
use hermetic::principles::polarity::{Qubit, X};
use hermetic::principles::rhythm::{detect_period, Pendulum, Rhythm};
use hermetic::principles::vibration::{intt, ntt};

fn main() {
    println!("HERMETIC COMPUTING\nSeven principles as Rust traits with laws.\n");
    mentalism();
    correspondence();
    vibration();
    polarity();
    rhythm();
    causality();
    generation();
    hash();
    cipher();
}

fn heading(title: &str, quote: &str) {
    println!("━━━ {title} ━━━\n\"{quote}\"\n");
}

fn mentalism() {
    heading("I. MENTALISM", "THE ALL is MIND; The Universe is Mental.");
    let thing = Information::Composite(vec![
        Information::Symbol("Thoth".into()),
        Information::Number(3.0),
        Information::Void,
    ]);
    let essence = thing.to_essence();
    println!("  {thing:?}\n  essence: {}", to_hex(&essence));
    println!(
        "  read back unchanged: {}\n",
        Information::from_essence(&essence) == Some(thing)
    );
}

fn correspondence() {
    heading("II. CORRESPONDENCE", "As above, so below; as below, so above.");
    let veil = AdditiveHomomorphism::new(7);
    let up = |x: u64| veil.ascend(&x).unwrap();
    println!("  veil(x) = 7x");
    println!(
        "  veil(3) + veil(5) = {}   veil(3 + 5) = {}",
        up(3) + up(5),
        up(8)
    );
    println!("  back down: {:?}\n", veil.descend(&up(8)));

    let (truth, life) = ("אמת".to_string(), "חיים".to_string());
    let value = |w: &String| HebrewGematria.ascend(w).unwrap();
    let both = HebrewGematria.join_below(&truth, &life);
    println!(
        "  gematria: {} + {} = {}, the value of the joined word: {}\n",
        value(&truth),
        value(&life),
        value(&truth) + value(&life),
        value(&both)
    );
}

fn vibration() {
    heading(
        "III. VIBRATION",
        "Nothing rests; everything moves; everything vibrates.",
    );
    let wave = [1, 0, 1, 0, 1, 0, 1, 0];
    let spectrum = ntt(&wave).unwrap();
    println!("  sequence:       {wave:?}\n  exact spectrum: {spectrum:?}");
    println!("  back again:     {:?}\n", intt(&spectrum).unwrap());
}

fn polarity() {
    heading(
        "IV. POLARITY",
        "Opposites are identical in nature, but different in degree.",
    );
    let zero = Qubit::zero();
    println!("  |0⟩        {zero}\n  H|0⟩       {}", zero.hadamard());
    println!("  HH|0⟩      {}", zero.hadamard().hadamard());
    let (plus, minus) = (Qubit::plus(), Qubit::minus());
    println!(
        "  |+⟩ and |−⟩ have the same odds, P(1) = {:.1} and {:.1}",
        plus.prob_one(),
        minus.prob_one()
    );
    println!(
        "  after H they never agree, P(1) = {:.1} and {:.1}",
        plus.hadamard().prob_one(),
        minus.hadamard().prob_one()
    );
    println!(
        "  H X H |+⟩  {}   (that is Z|+⟩)\n",
        plus.hadamard().apply(X).hadamard()
    );
}

fn rhythm() {
    heading("V. RHYTHM", "The pendulum-swing manifests in everything.");
    for (name, dampening) in [("free", 0.0), ("dampened", 0.7)] {
        let mut pendulum = Pendulum::new(1.0, 16);
        pendulum.dampen(dampening);
        let swing: Vec<String> = (0..16).map(|_| format!("{:+.1}", pendulum.tick())).collect();
        println!("  {name:<9} {}", swing.join(" "));
    }
    // 7^x mod 15: the sequence whose period gives away the factors of 15.
    let powers: Vec<f64> = (0..16)
        .scan(1u64, |v, _| Some(std::mem::replace(v, *v * 7 % 15) as f64))
        .collect();
    println!(
        "  7^x mod 15 = {powers:?}\n  {}\n",
        detect_period(&powers).unwrap()
    );
}

fn causality() {
    heading(
        "VI. CAUSE AND EFFECT",
        "Every Cause has its Effect; every Effect has its Cause.",
    );
    let three = Causal::originate(3u64, "three");
    let four = Causal::originate(4u64, "four");
    let sum = Causal::merge(&[&three, &four], |v| v[0] + v[1], "sum");
    let mut chain = CausalChain::new();
    for event in [&three, &four, &sum] {
        chain.record(event).unwrap();
    }
    print!("{chain}");
    let mut forged = chain.events().to_vec();
    forged[0].essence = 5u64.to_essence();
    println!(
        "  change a recorded value and reload: {:?}\n",
        CausalChain::from_events(forged).err()
    );
}

fn generation() {
    heading(
        "VII. GENERATION",
        "Everything has its Masculine and Feminine Principles.",
    );
    let entropy = b"illustration only, not random";
    for purpose in ["seal letters", "open doors"] {
        println!(
            "  for \"{purpose}\": {}",
            KeyForge::new(32).create(&KeySeed::new(entropy, purpose)).unwrap()
        );
    }
    let two = EmergentNumber::new(2);
    let four = EmergentNumber::emerge(&two, &two);
    println!("  {two} + {two} = {four}\n");
}

fn hash() {
    heading("THE HERMETIC HASH", "Seven stages, 256 bits.");
    let (a, b) = (
        hermetic_hash(b"As above, so below"),
        hermetic_hash(b"As above, so belov"),
    );
    println!(
        "  \"As above, so below\"  {}\n  \"As above, so belov\"  {}",
        to_hex(&a),
        to_hex(&b)
    );
    println!("  bits changed: {} of 256\n", bits_changed(&a, &b));
}

fn cipher() {
    heading("THE MAGNUM OPUS", "Solve et Coagula.");
    let (key, intent, nonce) = (
        b"As above, so below",
        b"protect the work",
        &[7; magnum_opus::NONCE_LEN],
    );
    let sealed = magnum_opus::seal(key, intent, nonce, b"The Stone is a state of being.");
    println!("  sealed:       {}", to_hex(&sealed));
    let read = |intent| magnum_opus::open(key, intent, nonce, &sealed).map(|m| String::from_utf8(m).unwrap());
    println!(
        "  right intent: {:?}\n  wrong intent: {:?}",
        read(intent),
        read(b"sell the work...")
    );
    println!("\n  A research artifact. Use an audited library to protect real data.");
}
