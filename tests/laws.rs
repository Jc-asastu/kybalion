// ============================================================================
// THE LAWS
//
// One section per principle. Each law from src/principles is checked on thousands
// of random cases. Each section ends with an impostor: something that looks like
// the principle and breaks its law. If an impostor ever passed, the law would be
// saying nothing.
//
//   cargo test --test laws
// ============================================================================
#![cfg(not(target_arch = "wasm32"))]

use hermetic::principles::causality::*;
use hermetic::principles::correspondence::*;
use hermetic::principles::generation::*;
use hermetic::principles::mentalism::*;
use hermetic::principles::polarity::*;
use hermetic::principles::rhythm::*;
use hermetic::principles::vibration::*;
use proptest::prelude::*;
use std::f64::consts::PI;

const CASES: u32 = 4096;

fn cases(n: u32) -> ProptestConfig {
    ProptestConfig::with_cases(n)
}

fn bytes(max: usize) -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..max)
}

// ============================================================================
// I. MENTALISM
// ============================================================================

fn information() -> impl Strategy<Value = Information> {
    let leaf = prop_oneof![
        Just(Information::Void),
        any::<f64>().prop_map(Information::Number),
        ".{0,8}".prop_map(Information::Symbol),
    ];
    leaf.prop_recursive(5, 64, 5, |inner| {
        prop::collection::vec(inner, 0..5).prop_map(Information::Composite)
    })
}

/// M1 for one value.
fn survives<T: Mentalism + PartialEq>(x: &T) -> bool {
    T::from_essence(&x.to_essence()).as_ref() == Some(x)
}

/// M2 for one byte string.
fn canonical<T: Mentalism>(essence: &[u8]) -> bool {
    T::from_essence(essence).is_none_or(|x| x.to_essence() == essence)
}

/// Impostor: a list encoded without lengths, so ["ab"] and ["a", "b"] are one.
#[derive(Debug, Clone, PartialEq)]
struct Glued(Vec<String>);

impl Mentalism for Glued {
    fn to_essence(&self) -> Vec<u8> {
        self.0.concat().into_bytes()
    }
    fn from_essence(essence: &[u8]) -> Option<Self> {
        Some(Glued(vec![String::from_utf8(essence.to_vec()).ok()?]))
    }
    fn plane(&self) -> Plane {
        Plane::Mental
    }
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn m1_nothing_is_lost(i in information(), f: f64, a: u64, b: i64, c: u32, d: i32, s: String, v in bytes(40)) {
        prop_assert!(survives(&i));
        prop_assert!(f.is_nan() || survives(&f));
        prop_assert!(survives(&a) && survives(&b) && survives(&c) && survives(&d));
        prop_assert!(survives(&s) && survives(&v));
    }

    #[test]
    fn m2_one_essence_each(i in information(), noise in bytes(40), at: prop::sample::Index, flip in 1..=255u8) {
        // Random bytes are rarely an essence, so also try essences with one byte
        // changed, one added and one removed.
        let real = i.to_essence();
        let mut changed = real.clone();
        changed[at.index(real.len())] ^= flip;
        let longer = [&real[..], &[flip]].concat();
        for b in [&noise[..], &real, &changed, &longer, &real[..real.len() - 1]] {
            prop_assert!(canonical::<Information>(b));
            prop_assert!(canonical::<f64>(b) && canonical::<u64>(b) && canonical::<String>(b));
        }
        prop_assert_eq!(Information::from_essence(&longer), None);
    }
}

#[test]
fn m_impostor_glued_lists_lose_their_seams() {
    assert!(!survives(&Glued(vec!["a".into(), "b".into()])));
}

// ============================================================================
// II. CORRESPONDENCE
// ============================================================================

fn hebrew() -> impl Strategy<Value = String> {
    "[א-ת]{0,20}"
}

/// Impostor: the shift that this project used to call a homomorphism.
struct Shift(u64);

impl Correspondence<u64, u64> for Shift {
    type Gap = std::convert::Infallible;
    fn ascend(&self, below: &u64) -> Result<u64, Self::Gap> {
        Ok(below.wrapping_add(self.0))
    }
    fn descend(&self, above: &u64) -> Result<u64, Self::Gap> {
        Ok(above.wrapping_sub(self.0))
    }
}

impl Homomorphism<u64, u64> for Shift {
    fn join_above(&self, x: &u64, y: &u64) -> u64 {
        x.wrapping_add(*y)
    }
    fn join_below(&self, x: &u64, y: &u64) -> u64 {
        x.wrapping_add(*y)
    }
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn c1_every_veil_keeps_addition(veil: u64, x: u64, y: u64) {
        prop_assert!(AdditiveHomomorphism::new(veil).preserves(&x, &y).unwrap());
    }

    #[test]
    fn c1_gematria_turns_joining_into_adding(x in hebrew(), y in hebrew()) {
        prop_assert!(HebrewGematria.preserves(&x, &y).unwrap());
    }

    #[test]
    fn c2_an_odd_veil_can_be_undone(half: u64, x: u64) {
        let veil = AdditiveHomomorphism::new(half | 1);
        prop_assert!(veil.verify_roundtrip(&x).unwrap());
        // Both ways, so the map is one-to-one and onto.
        prop_assert_eq!(veil.ascend(&veil.descend(&x).unwrap()).unwrap(), x);
    }

    #[test]
    fn c2_the_gap_of_an_even_veil_has_the_size_it_says(half in 1..=u64::MAX / 2, x: u64, steps: u64) {
        let veil = AdditiveHomomorphism::new(half * 2);
        let gap = veil.descend(&x).unwrap_err();
        // Moving by 2^64 / size does not show above. Moving by half of that does.
        let step = 1u64 << (64 - gap.log2_size);
        let up = |v: u64| veil.ascend(&v).unwrap();
        prop_assert_eq!(up(x), up(x.wrapping_add(step.wrapping_mul(steps))));
        prop_assert_ne!(up(x), up(x.wrapping_add(step / 2)));
    }

    #[test]
    fn c2_numbers_and_their_bytes(b: [u8; 8]) {
        prop_assert!(NumericBinaryCorrespondence.verify_roundtrip(&b).unwrap());
    }

    #[test]
    fn c3_composition_keeps_structure(veil: u64, x in hebrew(), y in hebrew()) {
        // Word -> number -> veiled number: joining words adds veiled numbers.
        let composed: ComposedCorrespondence<_, _, u64> =
            ComposedCorrespondence::new(AdditiveHomomorphism::new(veil), HebrewGematria);
        prop_assert!(composed.preserves(&x, &y).unwrap());
    }

    #[test]
    fn c3_composition_keeps_the_way_back(half: u64, b: [u8; 8]) {
        let composed: ComposedCorrespondence<_, _, u64> =
            ComposedCorrespondence::new(AdditiveHomomorphism::new(half | 1), NumericBinaryCorrespondence);
        prop_assert!(composed.verify_roundtrip(&b).unwrap());
    }

    #[test]
    fn c_impostor_a_shift_comes_back_but_keeps_no_structure(k in 1..u64::MAX, x: u64, y: u64) {
        prop_assert!(Shift(k).verify_roundtrip(&x).unwrap());
        prop_assert!(!Shift(k).preserves(&x, &y).unwrap());
    }

    #[test]
    fn gematria_is_not_one_way(value in 1..10_000u64) {
        // A word with any given value, found by spending it on the largest letters.
        let letters: Vec<(char, u64)> =
            ('א'..='ת').filter_map(|c| Some((c, hebrew_letter_value(c)?))).collect();
        let (mut word, mut left) = (String::new(), value);
        while left > 0 {
            let (letter, spent) = letters.iter().filter(|l| l.1 <= left).max_by_key(|l| l.1).unwrap();
            word.push(*letter);
            left -= spent;
        }
        prop_assert_eq!(HebrewGematria.ascend(&word).unwrap(), value);
    }
}

// ============================================================================
// III. VIBRATION
// ============================================================================

/// Lengths that divide PRIME - 1.
fn length() -> impl Strategy<Value = usize> {
    prop::sample::select(vec![1, 2, 3, 4, 5, 6, 8, 12, 15, 16, 17, 20, 32])
}

fn sequences() -> impl Strategy<Value = (Vec<u64>, Vec<u64>)> {
    let value = || prop_oneof![4 => 0..PRIME, 1 => Just(0), 1 => Just(PRIME - 1)];
    length().prop_flat_map(move |n| {
        (
            prop::collection::vec(value(), n),
            prop::collection::vec(value(), n),
        )
    })
}

fn times(a: u64, b: u64) -> u64 {
    (a as u128 * b as u128 % PRIME as u128) as u64
}

fn plus(a: u64, b: u64) -> u64 {
    ((a as u128 + b as u128) % PRIME as u128) as u64
}

/// Cyclic convolution from its definition.
fn convolve(a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut out = vec![0; n];
    for i in 0..n {
        for j in 0..n {
            out[(i + j) % n] = plus(out[(i + j) % n], times(a[i], b[j]));
        }
    }
    out
}

fn by_bin(a: &[u64], b: &[u64], f: impl Fn(u64, u64) -> u64) -> Vec<u64> {
    a.iter().zip(b).map(|(&x, &y)| f(x, y)).collect()
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn v1_there_and_back_exactly((a, _) in sequences()) {
        prop_assert_eq!(intt(&ntt(&a).unwrap()).unwrap(), a.clone());
        prop_assert_eq!(ntt(&intt(&a).unwrap()).unwrap(), a);
    }

    #[test]
    fn v2_linear((a, b) in sequences(), x in 0..PRIME, y in 0..PRIME) {
        let mixed = by_bin(&a, &b, |p, q| plus(times(x, p), times(y, q)));
        let apart = by_bin(&ntt(&a).unwrap(), &ntt(&b).unwrap(), |p, q| plus(times(x, p), times(y, q)));
        prop_assert_eq!(ntt(&mixed).unwrap(), apart);
    }

    #[test]
    fn v3_convolution_below_is_multiplication_above((a, b) in sequences()) {
        let product = by_bin(&ntt(&a).unwrap(), &ntt(&b).unwrap(), times);
        prop_assert_eq!(ntt(&convolve(&a, &b)).unwrap(), product);
    }

    #[test]
    fn v_impostor_a_wrong_root_breaks_the_laws((a, _) in sequences()) {
        // The same sums, with 3 where a root of unity should be.
        prop_assume!(a.len() > 1 && a.iter().any(|&x| x != 0));
        let evaluate = |v: &[u64], root: u64| -> Vec<u64> {
            (0..v.len())
                .map(|k| {
                    let x = (0..k).fold(1, |p, _| times(p, root));
                    v.iter().rev().fold(0, |sum, &c| plus(times(sum, x), c))
                })
                .collect()
        };
        let third = ((2 * PRIME as u128 + 1) / 3) as u64;
        prop_assert_eq!(times(3, third), 1);
        let back = evaluate(&evaluate(&a, 3), third);
        let scaled: Vec<u64> = a.iter().map(|&x| times(x, a.len() as u64)).collect();
        prop_assert_ne!(back, scaled);
    }
}

proptest! {
    #![proptest_config(cases(2048))]

    #[test]
    fn v4_the_analytic_view_gives_the_bytes_back(data in bytes(200)) {
        prop_assert_eq!(Spectrum::from_bytes(&data).to_bytes(data.len()), data);
    }

    #[test]
    fn v5_half_of_the_bins_are_enough(data in bytes(200)) {
        // Keep bins 0..=n/2 and rebuild the rest as mirror images.
        let mut spectrum = Spectrum::from_bytes(&data);
        spectrum.components.retain(|w| w.freq < 0.5 + 1e-9);
        let mirrored: Vec<Waveform> = spectrum.components.iter()
            .filter(|w| w.freq > 0.0 && w.freq < 0.5 - 1e-9)
            .map(|w| Waveform::new(1.0 - w.freq, w.amp, -w.phi))
            .collect();
        spectrum.components.extend(mirrored);
        prop_assert_eq!(spectrum.to_bytes(data.len()), data);
    }
}

// ============================================================================
// IV. POLARITY
// ============================================================================

const NEAR: f64 = 1e-9;

fn qubits() -> impl Strategy<Value = Qubit> {
    let part = || -1.0..1.0f64;
    (part(), part(), part(), part()).prop_filter_map("zero vector", |(a, b, c, d)| Qubit::new((a, b), (c, d)))
}

fn scale() -> impl Strategy<Value = SpectralValue> {
    (0.0..=1.0f64).prop_map(|p| SpectralValue::new("Temperature", "Cold", "Hot", p))
}

/// The same amplitudes, phase included.
fn same(a: &Qubit, b: &Qubit) -> bool {
    let ((a0, a1), (b0, b1)) = (a.amplitudes(), b.amplitudes());
    [a0.0 - b0.0, a0.1 - b0.1, a1.0 - b1.0, a1.1 - b1.1]
        .iter()
        .all(|d| d.abs() < NEAR)
}

/// The same point of the Bloch sphere: the same state for any experiment.
fn indistinguishable(a: &Qubit, b: &Qubit) -> bool {
    let (p, q) = (a.bloch(), b.bloch());
    [p.0 - q.0, p.1 - q.1, p.2 - q.2].iter().all(|d| d.abs() < NEAR)
}

fn gates() -> impl Strategy<Value = Gate> {
    prop::sample::select(vec![H, X, Z, S])
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn p1_p2_p4_the_scale(x in scale(), q in qubits(), degree in -3.0..3.0f64) {
        for position in [x.transmute(degree).pole_position(), q.transmute(degree).pole_position()] {
            prop_assert!((0.0..=1.0).contains(&position));
        }
        prop_assert_eq!(x.transmute(0.0), x.clone());
        prop_assert!((invert(&invert(&x)).pole_position() - x.pole_position()).abs() < NEAR);
        prop_assert!((invert(&invert(&q)).pole_position() - q.pole_position()).abs() < NEAR);
    }

    #[test]
    fn p3_degrees_add_up_away_from_the_poles(x in scale(), a in -1.0..1.0f64, b in -1.0..1.0f64) {
        let stop = x.pole_position() + a;
        let (two_steps, one_step) = (x.transmute(a).transmute(b), x.transmute(a + b));
        if (0.0..=1.0).contains(&stop) {
            prop_assert!((two_steps.pole_position() - one_step.pole_position()).abs() < NEAR);
        } else if (0.01..0.99).contains(&one_step.pole_position()) {
            // Hitting the wall loses the overshoot.
            let lost = if stop > 1.0 { stop - 1.0 } else { stop };
            prop_assume!(lost.abs() > 0.001);
            prop_assert!((two_steps.pole_position() - one_step.pole_position()).abs() > 1e-4);
        }
    }

    #[test]
    fn p5_gates_keep_the_norm(q in qubits(), path in prop::collection::vec(gates(), 0..30)) {
        let end = path.iter().fold(q, |q, g| q.apply(*g));
        prop_assert!((end.prob_zero() + end.prob_one() - 1.0).abs() < NEAR);
    }

    #[test]
    fn p6_solve_et_coagula(q in qubits()) {
        prop_assert!(same(&q.hadamard().hadamard(), &q));
        // On the Bloch sphere: (x, y, z) -> (z, -y, x)
        let ((x, y, z), (hx, hy, hz)) = (q.bloch(), q.hadamard().bloch());
        prop_assert!((hx - z).abs() < NEAR && (hy + y).abs() < NEAR && (hz - x).abs() < NEAR);
    }

    #[test]
    fn p7_phase_is_polarity_seen_from_the_side(q in qubits()) {
        prop_assert!(same(&q.hadamard().apply(X).hadamard(), &q.apply(Z)));
        prop_assert!(same(&q.hadamard().apply(Z).hadamard(), &q.apply(X)));
    }

    #[test]
    fn p8_global_phase_cannot_be_observed(q in qubits(), t in 0.0..2.0 * PI, path in prop::collection::vec(gates(), 0..10)) {
        let turned = q.global_phase(t);
        prop_assert!(indistinguishable(&q, &turned));
        let run = |start: Qubit| path.iter().fold(start, |q, g| q.apply(*g)).prob_one();
        prop_assert!((run(q) - run(turned)).abs() < NEAR);
    }

    #[test]
    fn p9_relative_phase_can(q in qubits(), t in 0.0..2.0 * PI) {
        // Not in the odds of a direct measurement...
        prop_assert!((q.phase_shift(t).prob_one() - q.prob_one()).abs() < NEAR);
        // ...but after H the odds of |0> + e^(it)|1> are cos^2(t/2) and sin^2(t/2).
        let after = Qubit::plus().phase_shift(t).hadamard();
        prop_assert!((after.prob_zero() - (t / 2.0).cos().powi(2)).abs() < NEAR);
    }

    #[test]
    fn p10_measuring_twice(q in qubits(), first in 0.0..1.0f64, second in 0.0..1.0f64) {
        let once = q.measure(first);
        let twice = once.collapsed.measure(second);
        prop_assert_eq!(once.value, twice.value);
        prop_assert_eq!(twice.probability, 1.0);
    }

    #[test]
    fn p_impostor_reflecting_the_sphere_is_not_a_gate(q in qubits()) {
        // `invert` swaps the poles like X does, but keeps the phase where X turns it
        // around. No quantum gate does that.
        let (mirror, gate) = (invert(&q).bloch(), q.apply(X).bloch());
        prop_assert!((mirror.2 - gate.2).abs() < NEAR);
        prop_assert!((mirror.1 + gate.1).abs() < NEAR);
        prop_assume!(q.bloch().1.abs() > 0.01);
        prop_assert!(!indistinguishable(&invert(&q), &q.apply(X)));
    }
}

#[test]
fn p9_plus_and_minus() {
    assert!((Qubit::plus().prob_one() - Qubit::minus().prob_one()).abs() < NEAR);
    assert!((Qubit::plus().hadamard().prob_zero() - 1.0).abs() < NEAR);
    assert!((Qubit::minus().hadamard().prob_one() - 1.0).abs() < NEAR);
}

// ============================================================================
// V. RHYTHM
// ============================================================================

fn pendulums() -> impl Strategy<Value = Pendulum> {
    (-100.0..100.0f64, 1..200u64, 0..500u32).prop_map(|(amplitude, period, ticks)| {
        let mut p = Pendulum::new(amplitude, period);
        (0..ticks).for_each(|_| {
            p.tick();
        });
        p
    })
}

/// The least p for which the pattern, repeated forever, equals itself shifted by p.
fn least_period(pattern: &[u8]) -> usize {
    let n = pattern.len();
    (1..=n)
        .find(|&p| n.is_multiple_of(p) && (0..n).all(|i| pattern[i] == pattern[(i + p) % n]))
        .unwrap()
}

/// Impostor: a swing that loses a little every tick.
fn leaky(tick: u64, period: u64) -> f64 {
    0.99f64.powi(tick as i32) * (2.0 * PI * tick as f64 / period as f64).sin()
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn r1_return(mut p in pendulums(), dampening in 0.0..1.0f64) {
        p.dampen(dampening);
        let (value, phase) = (p.value(), p.phase());
        prop_assert!((0.0..1.0).contains(&phase));
        for _ in 0..p.period() {
            let state = p.tick();
            prop_assert_eq!(state, p.value());
        }
        prop_assert_eq!((p.value(), p.phase()), (value, phase));
    }

    #[test]
    fn r2_equal_swings(amplitude in -100.0..100.0f64, half in 1..100u64, start in 0..200u64) {
        let mut p = Pendulum::new(amplitude, 2 * half);
        (0..start).for_each(|_| { p.tick(); });
        let right = p.value();
        (0..half).for_each(|_| { p.tick(); });
        prop_assert!((right + p.value()).abs() < NEAR);
    }

    #[test]
    fn r3_compensation(p in pendulums()) {
        prop_assert!((p.value() + p.amplitude * p.compensate()).abs() < NEAR);
    }

    #[test]
    fn r4_hidden_period(pattern in prop::collection::vec(0..4u8, 2..12), extra in 0..40usize) {
        // A small alphabet makes patterns that repeat inside themselves.
        let least = least_period(&pattern);
        prop_assume!(least > 1);
        let values: Vec<f64> = pattern.iter().cycle().take(2 * pattern.len() + extra).map(|&v| v as f64).collect();
        let found = detect_period(&values).unwrap();
        prop_assert_eq!(found.period, least);
        prop_assert!(found.confidence > 1.0 - NEAR);
    }

    #[test]
    fn r_impostor_a_leaky_swing_never_returns(period in 3..200u64, start in 1..200u64) {
        prop_assume!(start * 2 % period != 0);
        prop_assert!((leaky(start, period) - leaky(start + period, period)).abs() > 1e-6);
    }
}

// ============================================================================
// VI. CAUSALITY
// ============================================================================

/// A random history: each step has up to three earlier causes.
fn histories() -> impl Strategy<Value = Vec<CausalEvent>> {
    let step = (
        any::<u64>(),
        "[a-c]{0,3}",
        prop::collection::vec(any::<prop::sample::Index>(), 0..4),
    );
    prop::collection::vec(step, 1..12).prop_map(|steps| {
        let mut chain = CausalChain::new();
        let mut done: Vec<Causal<u64>> = Vec::new();
        for (value, words, causes) in steps {
            let next = if causes.is_empty() || done.is_empty() {
                Causal::originate(value, &words)
            } else {
                let causes: Vec<&Causal<u64>> = causes.iter().map(|i| i.get(&done)).collect();
                Causal::merge(
                    &causes,
                    |v| v.iter().fold(value, |a, b| a.wrapping_add(**b)),
                    &words,
                )
            };
            chain.record(&next).unwrap();
            done.push(next);
        }
        chain.events().to_vec()
    })
}

/// Change one thing in one event. `None` if this change would do nothing.
fn tamper(mut e: CausalEvent, what: u8, bit: usize, other: CausalId) -> Option<CausalEvent> {
    match what {
        0 => {
            let at = bit % (8 * e.essence.len());
            e.essence[at / 8] ^= 1 << (at % 8);
        }
        1 => e.essence.push(0),
        2 => e.description.push('x'),
        3 => {
            e.plane = if e.plane == Plane::Mental {
                Plane::Physical
            } else {
                Plane::Mental
            }
        }
        4 => e.depth ^= 1 << (bit % 32),
        5 => {
            e.parents.pop()?;
        }
        6 => e.parents.push(other),
        _ => {
            let before = e.parents.clone();
            e.parents.reverse();
            if e.parents == before {
                return None;
            }
        }
    }
    Some(e)
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn k1_the_id_commits(a: u64, b: u64, s in "[a-c]{0,3}", t in "[a-c]{0,3}") {
        let (x, y) = (Causal::originate(a, &s), Causal::originate(b, &t));
        prop_assert_eq!(x.id == y.id, a == b && s == t);
        // The same words over different parents are different events.
        let (p, q) = (x.propagate(|_| 0u64, "same"), y.propagate(|_| 0u64, "same"));
        prop_assert_eq!(p.id == q.id, x.id == y.id);
        prop_assert_ne!(x.transcend(Plane::Physical).id, x.transcend(Plane::Spiritual).id);
    }

    #[test]
    fn k2_no_missing_causes(events in histories(), at: prop::sample::Index) {
        // Drop one event. If anything came from it, the chain does not load.
        let gone = at.get(&events).id;
        let left: Vec<_> = events.iter().filter(|e| e.id != gone).cloned().collect();
        let needed = left.iter().any(|e| e.parents.contains(&gone));
        prop_assert_eq!(CausalChain::from_events(left).is_err(), needed);
    }

    #[test]
    fn k3_no_quiet_changes(events in histories(), at: prop::sample::Index, what in 0..8u8, bit: usize) {
        prop_assert!(CausalChain::from_events(events.clone()).is_ok());
        let i = at.index(events.len());
        let changed = tamper(events[i].clone(), what, bit, events[0].id);
        prop_assume!(changed.is_some());
        let mut forged = events.clone();
        forged[i] = changed.unwrap();
        prop_assert_eq!(CausalChain::from_events(forged).err(), Some(Broken::Altered(events[i].id)));
    }

    #[test]
    fn k4_full_lineage(events in histories(), at: prop::sample::Index) {
        // Ancestors by brute force: keep adding parents until nothing changes.
        let id = at.get(&events).id;
        let mut expected = vec![id];
        let mut next = 0;
        while next < expected.len() {
            let e = events.iter().find(|e| e.id == expected[next]).unwrap();
            for p in &e.parents {
                if !expected.contains(p) {
                    expected.push(*p);
                }
            }
            next += 1;
        }
        let chain = CausalChain::from_events(events).unwrap();
        let mut found: Vec<CausalId> = chain.trace(id).iter().map(|e| e.id).collect();
        prop_assert_eq!(found[0], id);
        prop_assert_eq!(found.len(), expected.len());
        found.retain(|f| !expected.contains(f));
        prop_assert!(found.is_empty());
    }

    #[test]
    fn k5_the_root_commits(events in histories(), new: u64) {
        let chain = CausalChain::from_events(events.clone()).unwrap();
        // Cut the end off: still a valid chain, but the root tells.
        let cut = CausalChain::from_events(events[..events.len() - 1].to_vec()).unwrap();
        prop_assume!(cut.len() != chain.len());
        prop_assert_ne!(cut.root(), chain.root());
        // Rewrite history from the start, consistently: also valid, also told.
        let mut rewritten = CausalChain::new();
        rewritten.record(&Causal::originate(new, "another beginning")).unwrap();
        prop_assert_ne!(rewritten.root(), chain.root());
        prop_assert_eq!(CausalChain::from_events(events).unwrap().root(), chain.root());
    }
}

#[test]
fn k_impostor_an_id_without_the_value_misses_the_change() {
    // The old id: FNV-1a of the intent, and nothing else.
    let old_id = |_value: u64, intent: &str| {
        intent.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        })
    };
    assert_eq!(old_id(1, "pay Thoth"), old_id(1_000_000, "pay Thoth"));
    assert_ne!(
        Causal::originate(1u64, "pay Thoth").id,
        Causal::originate(1_000_000u64, "pay Thoth").id
    );
}

// ============================================================================
// VII. GENERATION
// ============================================================================

fn bits_apart(a: &[u8], b: &[u8]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}

fn key(entropy: &[u8], purpose: &str) -> Vec<u8> {
    KeyForge::new(32)
        .create(&KeySeed::new(entropy, purpose))
        .unwrap()
        .bytes
}

/// Impostor: a form that takes the remainder instead of rejecting.
fn reduced(candidate: u8, order: u8) -> u8 {
    candidate % order
}

proptest! {
    #![proptest_config(cases(CASES))]

    #[test]
    fn g1_g2_form_chooses_and_does_not_invent(entropy in bytes(40), purpose in ".{0,10}", order in prop::collection::vec(any::<u8>(), 1..8)) {
        let (forge, seed) = (KeyForge::below(&order), KeySeed::new(&entropy, &purpose));
        let possibilities = forge.generate(&seed);
        let creation = forge.create(&seed);
        prop_assert_eq!(&creation, &forge.form(&possibilities));
        if let Some(made) = creation {
            prop_assert_eq!(&made.bytes, &possibilities[made.generation]);
            prop_assert_eq!(forge.form(&possibilities[..made.generation]), None);
        }
    }

    #[test]
    fn g3_the_whole_seed_counts(entropy in prop::collection::vec(any::<u8>(), 1..200), purpose in "[a-z]{1,200}", bit: prop::sample::Index) {
        let base = key(&entropy, &purpose);
        let at = bit.index(8 * entropy.len());
        let mut other = entropy.clone();
        other[at / 8] ^= 1 << (at % 8);
        // 256 fair coins fall outside 128 +- 72 once in 10^19.
        prop_assert!((56..=200).contains(&bits_apart(&base, &key(&other, &purpose))));
        // Flip the lowest bit of one letter of the purpose.
        let at = bit.index(purpose.len());
        let mut letters = purpose.clone().into_bytes();
        letters[at] ^= 1;
        let other = String::from_utf8(letters).unwrap();
        prop_assert!((56..=200).contains(&bits_apart(&base, &key(&entropy, &other))));
    }

    #[test]
    fn g4_no_ambiguity(text in "[a-z]{1,60}", a: prop::sample::Index, b: prop::sample::Index) {
        let (a, b) = (a.index(text.len() + 1), b.index(text.len() + 1));
        prop_assume!(a != b);
        prop_assert_ne!(key(&text.as_bytes()[..a], &text[a..]), key(&text.as_bytes()[..b], &text[b..]));
    }

    #[test]
    fn g5_the_form_is_kept(entropy in bytes(40), order in 2..u64::MAX) {
        let made = KeyForge::below(&order.to_be_bytes()).create(&KeySeed::new(&entropy, "range")).unwrap();
        let number = made.bytes.iter().fold(0u64, |n, &b| n << 8 | b as u64);
        prop_assert!((1..order).contains(&number));
    }

    #[test]
    fn emergence_is_addition(a: u64, b: u64, c: u64) {
        let n = EmergentNumber::new;
        let join = |x: &EmergentNumber, y: &EmergentNumber| EmergentNumber::emerge(x, y);
        prop_assert_eq!(join(&n(a), &n(b)), join(&n(b), &n(a)));
        prop_assert_eq!(join(&join(&n(a), &n(b)), &n(c)), join(&n(a), &join(&n(b), &n(c))));
        prop_assert_eq!(join(&n(a), &n(0)), n(a));
    }
}

#[test]
fn g5_rejection_is_even_and_reduction_is_not() {
    // Keys below 200 from one byte. Rejecting: every key is as likely as any other.
    // Reducing 0..=255 modulo 200: keys below 56 come up twice as often.
    let forge = KeyForge::below(&[200]);
    let (mut rejected, mut remainders) = ([0u32; 200], [0u32; 200]);
    let n = 199 * 40;
    for i in 0..n as u32 {
        let made = forge.create(&KeySeed::new(&i.to_le_bytes(), "even")).unwrap();
        rejected[made.bytes[0] as usize] += 1;
        remainders[reduced(i as u8, 200) as usize] += 1;
    }
    let chi2 = |counts: &[u32], expected: f64| -> f64 {
        counts
            .iter()
            .map(|&c| (c as f64 - expected).powi(2) / expected)
            .sum()
    };
    assert_eq!(rejected[0], 0);
    // 198 degrees of freedom: mean 198, standard deviation 20.
    let even = chi2(&rejected[1..], 40.0);
    assert!((100.0..300.0).contains(&even), "{even}");
    assert!(chi2(&remainders, n as f64 / 200.0) > 500.0);
}
