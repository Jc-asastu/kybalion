// ============================================================================
// VI. CAUSE AND EFFECT — The Principle of Causality
// "Every Cause has its Effect; every Effect has its Cause; everything happens
//  according to Law; Chance is but a name for Law not recognized."
//
// Reading: a value that carries where it came from, and a ledger of such values in
// which nothing can be changed without it showing.
//
// Laws:
//   K1. The id commits:     change the value, the description, the plane, the depth
//                           or any parent, and the id changes
//   K2. No missing causes:  a chain refuses an effect whose causes it does not hold
//   K3. No quiet changes:   a chain with any altered event does not load
//   K4. Full lineage:       trace(id) is the event and all of its ancestors, through
//                           every parent
//   K5. The root commits:   change, drop, add or reorder events and the root changes
//
// K1, K3 and K5 hold up to collisions of the hash, which has not been cryptanalysed.
//
// What the chain does not prove:
//   - That a description is true. The id covers the words "doubled", not the act.
//   - That nobody rewrote everything. Whoever holds the whole chain can compute a new
//     consistent one. Keep the root somewhere else and compare. Blockchains add
//     signatures and consensus for this; there is none here.
//
// "Chance is but a name for Law not recognized" is the Kybalion's claim, not a result
// of physics. Bell's theorem rules out local hidden causes for quantum outcomes. And
// entangled particles are correlated without one measurement causing the other: no
// signal passes between them.
// ============================================================================

use super::mentalism::{Mentalism, Plane};
use crate::athanor::{Athanor, Domain};
use std::collections::HashSet;
use std::fmt;

/// 256-bit identifier of a causal event, computed from its content.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CausalId([u8; 32]);

impl CausalId {
    fn commit(essence: &[u8], description: &str, plane: Plane, depth: u32, parents: &[CausalId]) -> Self {
        let (plane, depth) = ([plane as u8], depth.to_le_bytes());
        let mut parts: Vec<&[u8]> = vec![essence, description.as_bytes(), &plane, &depth];
        parts.extend(parents.iter().map(|p| &p.0[..]));
        CausalId(Athanor::of_parts(Domain::Cause, &parts).stone())
    }
}

/// The first eight bytes. Compare ids with `==`, not by their short form.
impl fmt::Display for CausalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0[..8].iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for CausalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// A value that knows where it came from.
#[derive(Debug, Clone)]
pub struct Causal<T: Mentalism> {
    pub value: T,
    pub id: CausalId,
    pub origin: Origin,
    pub plane: Plane,
    /// Longest path back to a First Cause
    pub depth: u32,
}

#[derive(Debug, Clone)]
pub enum Origin {
    /// First Cause: input from outside.
    Prima { intent: String },
    /// Derived from one or more causes.
    Derived {
        description: String,
        parents: Vec<CausalId>,
    },
}

impl<T: Mentalism> Causal<T> {
    /// Begin a chain.
    pub fn originate(value: T, intent: &str) -> Self {
        let plane = Plane::Mental;
        Self {
            id: CausalId::commit(&value.to_essence(), intent, plane, 0, &[]),
            value,
            origin: Origin::Prima {
                intent: intent.to_string(),
            },
            plane,
            depth: 0,
        }
    }

    fn derive(value: T, description: &str, plane: Plane, depth: u32, parents: Vec<CausalId>) -> Self {
        Self {
            id: CausalId::commit(&value.to_essence(), description, plane, depth, &parents),
            value,
            origin: Origin::Derived {
                description: description.to_string(),
                parents,
            },
            plane,
            depth,
        }
    }

    /// One cause, one effect.
    pub fn propagate<U: Mentalism>(&self, f: impl FnOnce(&T) -> U, description: &str) -> Causal<U> {
        let value = f(&self.value);
        Causal::derive(value, description, self.plane, self.depth + 1, vec![self.id])
    }

    /// Several causes, one effect.
    pub fn merge<U: Mentalism>(
        causes: &[&Causal<T>],
        f: impl FnOnce(&[&T]) -> U,
        description: &str,
    ) -> Causal<U> {
        let values: Vec<&T> = causes.iter().map(|c| &c.value).collect();
        let depth = causes.iter().map(|c| c.depth).max().unwrap_or(0) + 1;
        let parents = causes.iter().map(|c| c.id).collect();
        Causal::derive(f(&values), description, Plane::Mental, depth, parents)
    }

    /// The same value on another plane. That is also a change, so it is recorded as
    /// an effect of this event.
    pub fn transcend(&self, target: Plane) -> Self {
        Self::derive(
            self.value.clone(),
            "transcend",
            target,
            self.depth + 1,
            vec![self.id],
        )
    }

    pub fn is_prima(&self) -> bool {
        matches!(self.origin, Origin::Prima { .. })
    }

    /// Empty for a First Cause.
    pub fn parent_ids(&self) -> &[CausalId] {
        match &self.origin {
            Origin::Prima { .. } => &[],
            Origin::Derived { parents, .. } => parents,
        }
    }
}

impl<T: Mentalism> fmt::Display for Causal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] depth={} plane={:?} ", self.id, self.depth, self.plane)?;
        match &self.origin {
            Origin::Prima { intent } => write!(f, "Prima(\"{intent}\")"),
            Origin::Derived { description, parents } => {
                write!(f, "Derived(\"{description}\", causes: {})", parents.len())
            }
        }
    }
}

// ============================================================================
// CAUSAL CHAIN
// ============================================================================

/// One line of the ledger, with everything its id commits to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CausalEvent {
    pub id: CausalId,
    /// The recorded value, as bytes
    pub essence: Vec<u8>,
    pub description: String,
    pub parents: Vec<CausalId>,
    pub depth: u32,
    pub plane: Plane,
}

/// Why an event does not belong in a chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    /// The content does not match the id.
    Altered(CausalId),
    /// A cause is not in the chain before its effect.
    MissingCause { effect: CausalId, cause: CausalId },
    /// The depth is not one more than the deepest cause, or an effect has no cause.
    WrongDepth(CausalId),
}

/// An append-only ledger. Every event in it has passed every check, because
/// [`record`](Self::record) and [`from_events`](Self::from_events) are the only
/// ways in.
#[derive(Debug, Clone, Default)]
pub struct CausalChain {
    events: Vec<CausalEvent>,
}

impl CausalChain {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an event. Its causes must be in the chain already. Adding the same event
    /// twice changes nothing.
    pub fn record<T: Mentalism>(&mut self, causal: &Causal<T>) -> Result<(), Broken> {
        let (Origin::Prima { intent: text }
        | Origin::Derived {
            description: text, ..
        }) = &causal.origin;
        self.push(CausalEvent {
            id: causal.id,
            essence: causal.value.to_essence(),
            description: text.clone(),
            parents: causal.parent_ids().to_vec(),
            depth: causal.depth,
            plane: causal.plane,
        })
    }

    /// Load a chain that came from somewhere else. Fails at the first event that was
    /// altered or whose causes are missing.
    pub fn from_events(events: impl IntoIterator<Item = CausalEvent>) -> Result<Self, Broken> {
        let mut chain = Self::new();
        events.into_iter().try_for_each(|event| chain.push(event))?;
        Ok(chain)
    }

    // ponytail: linear search per parent. Index by id if chains grow past a few thousand.
    fn push(&mut self, e: CausalEvent) -> Result<(), Broken> {
        if CausalId::commit(&e.essence, &e.description, e.plane, e.depth, &e.parents) != e.id {
            return Err(Broken::Altered(e.id));
        }
        let mut depth = 0;
        for &cause in &e.parents {
            let parent = self
                .find(cause)
                .ok_or(Broken::MissingCause { effect: e.id, cause })?;
            depth = depth.max(parent.depth + 1);
        }
        if depth != e.depth {
            return Err(Broken::WrongDepth(e.id));
        }
        if self.find(e.id).is_none() {
            self.events.push(e);
        }
        Ok(())
    }

    pub fn find(&self, id: CausalId) -> Option<&CausalEvent> {
        self.events.iter().find(|e| e.id == id)
    }

    /// The event and all of its ancestors, latest first. Empty if the id is unknown.
    pub fn trace(&self, id: CausalId) -> Vec<&CausalEvent> {
        let mut wanted = HashSet::from([id]);
        // Causes always come before effects, so one pass backwards finds them all.
        let backwards = self.events.iter().rev();
        backwards
            .filter(|e| {
                let found = wanted.contains(&e.id);
                if found {
                    wanted.extend(&e.parents);
                }
                found
            })
            .collect()
    }

    /// One id for the whole chain, in order. Keep a copy elsewhere to notice a chain
    /// that was cut short or rewritten from the start.
    pub fn root(&self) -> CausalId {
        let ids: Vec<&[u8]> = self.events.iter().map(|e| &e.id.0[..]).collect();
        CausalId(Athanor::of_parts(Domain::Cause, &ids).stone())
    }

    pub fn events(&self) -> &[CausalEvent] {
        &self.events
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn max_depth(&self) -> u32 {
        self.events.iter().map(|e| e.depth).max().unwrap_or(0)
    }
}

impl fmt::Display for CausalChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Causal Chain ({} events, max depth {}):",
            self.len(),
            self.max_depth()
        )?;
        for event in &self.events {
            let indent = "  ".repeat(event.depth as usize + 1);
            let parents: Vec<String> = event.parents.iter().map(|p| p.to_string()).collect();
            let causes = if parents.is_empty() {
                "PRIMA".to_string()
            } else {
                parents.join(" + ")
            };
            writeln!(f, "{indent}[{}] {} ← {causes}", event.id, event.description)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_history() {
        let three = Causal::originate(3u64, "three");
        let four = Causal::originate(4u64, "four");
        let sum = Causal::merge(&[&three, &four], |v| v[0] + v[1], "sum");
        let word = sum.propagate(|x| format!("{x:x}"), "spelled");
        let risen = word.transcend(Plane::Spiritual);
        assert_eq!((sum.value, word.value.as_str()), (7, "7"));
        assert_eq!((risen.depth, risen.plane), (3, Plane::Spiritual));
        assert!(three.is_prima() && !sum.is_prima());

        let mut chain = CausalChain::new();
        chain.record(&three).unwrap();
        chain.record(&four).unwrap();
        chain.record(&sum).unwrap();
        chain.record(&word).unwrap();
        chain.record(&word).unwrap(); // again: no change
        chain.record(&risen).unwrap();
        assert_eq!((chain.len(), chain.max_depth()), (5, 3));

        // Both causes of the sum are in the lineage.
        let lineage = chain.trace(risen.id);
        let names: Vec<&str> = lineage.iter().map(|e| e.description.as_str()).collect();
        assert_eq!(names, ["transcend", "spelled", "sum", "four", "three"]);
    }

    #[test]
    fn effects_without_causes_are_refused() {
        let mut chain = CausalChain::new();
        let first = Causal::originate(1u64, "first");
        let second = first.propagate(|x| x + 1, "second");
        assert_eq!(
            chain.record(&second),
            Err(Broken::MissingCause {
                effect: second.id,
                cause: first.id
            })
        );
        let nothing: [&Causal<u64>; 0] = [];
        let orphan = Causal::merge(&nothing, |_| 0u64, "from nothing");
        assert_eq!(chain.record(&orphan), Err(Broken::WrongDepth(orphan.id)));
    }

    #[test]
    fn a_value_changed_after_the_fact_is_refused() {
        let mut gold = Causal::originate(100u64, "gold in the chest");
        gold.value = 1000;
        assert_eq!(CausalChain::new().record(&gold), Err(Broken::Altered(gold.id)));
    }
}
