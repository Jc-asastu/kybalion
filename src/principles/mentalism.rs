// ============================================================================
// I. MENTALISM — The Principle of Information
// "THE ALL is MIND; The Universe is Mental."
//
// Reading: a value is what can be written down and read back. Its essence is a
// string of bytes, whatever the type.
//
// Laws:
//   M1. Nothing is lost:      from_essence(to_essence(x)) = Some(x)
//   M2. One essence each:     from_essence(b) = Some(x)  implies  to_essence(x) = b
//
// M1 excludes NaN, which is refused, and nesting deeper than MAX_DEPTH.
// Together the laws say that to_essence is one-to-one, so a hash of the essence
// commits to the value. Causality relies on that.
//
// For Vec<u8> both laws are trivial: the essence is the value. For numbers and
// strings they lean on the standard library. Information is where they can break.
//
// The planes are a metaphor. They sort values into three named groups and nothing
// is computed from them. The plane follows from the value, so there is no way to
// move a value to another plane and keep the value. (An earlier version had
// `densify` and `sublimate`, which claimed to do that and returned a copy.)
// ============================================================================

use std::fmt::Debug;

/// The planes of manifestation, from most dense to most subtle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Plane {
    Physical,
    Mental,
    Spiritual,
}

/// Anything that can be reduced to bytes and rebuilt from them.
/// See the laws at the top of this file.
pub trait Mentalism: Debug + Clone {
    /// Dissolve into pure information.
    fn to_essence(&self) -> Vec<u8>;

    /// Manifest from information. `None` if the bytes are not the essence of
    /// anything of this type.
    fn from_essence(essence: &[u8]) -> Option<Self>;

    /// Which plane this value belongs to. A label.
    fn plane(&self) -> Plane;
}

/// Information itself: a number, a symbol, a list of these, or nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum Information {
    /// Pure numeric value
    Number(f64),
    /// A name, a word, a sigil
    Symbol(String),
    /// Structured information
    Composite(Vec<Information>),
    /// Void: the absence that contains all potential (Ain Soph)
    Void,
}

/// How deep a Composite may nest and still be read back. Without a limit, a short
/// hostile input could exhaust the stack.
pub const MAX_DEPTH: usize = 64;

/// Split `n` bytes off the front.
fn take<'a>(bytes: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, tail) = bytes.split_at_checked(n)?;
    *bytes = tail;
    Some(head)
}

fn take_u64(bytes: &mut &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(take(bytes, 8)?.try_into().ok()?))
}

fn read(bytes: &mut &[u8], depth: usize) -> Option<Information> {
    match take(bytes, 1)?[0] {
        0 => Some(Information::Void),
        1 => f64::from_essence(take(bytes, 8)?).map(Information::Number),
        2 => {
            let length = take_u64(bytes)?.try_into().ok()?;
            String::from_essence(take(bytes, length)?).map(Information::Symbol)
        }
        3 if depth > 0 => {
            // The count is not trusted: parts are read until the bytes run out.
            let count = take_u64(bytes)?;
            let parts: Option<Vec<_>> = (0..count).map(|_| read(bytes, depth - 1)).collect();
            parts.map(Information::Composite)
        }
        _ => None,
    }
}

/// Encoding: one tag byte (0 Void, 1 Number, 2 Symbol, 3 Composite), then the
/// number's bits, or a length and UTF-8, or a count and the parts.
impl Mentalism for Information {
    fn to_essence(&self) -> Vec<u8> {
        match self {
            Information::Void => vec![0],
            Information::Number(n) => [vec![1], n.to_essence()].concat(),
            Information::Symbol(s) => [&[2], &(s.len() as u64).to_le_bytes()[..], s.as_bytes()].concat(),
            Information::Composite(parts) => {
                let mut bytes = vec![3];
                bytes.extend((parts.len() as u64).to_le_bytes());
                parts.iter().for_each(|p| bytes.extend(p.to_essence()));
                bytes
            }
        }
    }

    fn from_essence(mut essence: &[u8]) -> Option<Self> {
        let value = read(&mut essence, MAX_DEPTH)?;
        essence.is_empty().then_some(value)
    }

    fn plane(&self) -> Plane {
        match self {
            Information::Void => Plane::Spiritual,
            Information::Symbol(_) => Plane::Mental,
            Information::Number(_) => Plane::Physical,
            // A composite sits on the plane of its highest part.
            Information::Composite(parts) => {
                parts.iter().map(|p| p.plane()).max().unwrap_or(Plane::Spiritual)
            }
        }
    }
}

impl Mentalism for f64 {
    fn to_essence(&self) -> Vec<u8> {
        self.to_bits().to_le_bytes().to_vec()
    }

    /// NaN is refused: it is not equal even to itself.
    fn from_essence(essence: &[u8]) -> Option<Self> {
        let value = f64::from_bits(u64::from_le_bytes(essence.try_into().ok()?));
        (!value.is_nan()).then_some(value)
    }

    fn plane(&self) -> Plane {
        Plane::Physical
    }
}

macro_rules! integers {
    ($($int:ty),*) => {$(
        impl Mentalism for $int {
            fn to_essence(&self) -> Vec<u8> {
                self.to_le_bytes().to_vec()
            }

            fn from_essence(essence: &[u8]) -> Option<Self> {
                Some(<$int>::from_le_bytes(essence.try_into().ok()?))
            }

            fn plane(&self) -> Plane {
                Plane::Physical
            }
        }
    )*};
}
integers!(u32, i32, u64, i64);

impl Mentalism for String {
    fn to_essence(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }

    fn from_essence(essence: &[u8]) -> Option<Self> {
        String::from_utf8(essence.to_vec()).ok()
    }

    fn plane(&self) -> Plane {
        Plane::Mental
    }
}

impl Mentalism for Vec<u8> {
    fn to_essence(&self) -> Vec<u8> {
        self.clone()
    }

    fn from_essence(essence: &[u8]) -> Option<Self> {
        Some(essence.to_vec())
    }

    fn plane(&self) -> Plane {
        Plane::Physical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn information_planes() {
        assert_eq!(Information::Void.plane(), Plane::Spiritual);
        assert_eq!(Information::Symbol("Hermes".into()).plane(), Plane::Mental);
        assert_eq!(Information::Number(7.0).plane(), Plane::Physical);
        assert!(Plane::Physical < Plane::Mental && Plane::Mental < Plane::Spiritual);
    }

    #[test]
    fn nan_cannot_manifest() {
        assert_eq!(f64::from_essence(&f64::NAN.to_essence()), None);
        let hidden = Information::Composite(vec![Information::Number(f64::NAN)]);
        assert_eq!(Information::from_essence(&hidden.to_essence()), None);
    }

    #[test]
    fn hostile_essences_are_refused() {
        // A count or length far larger than the bytes that follow.
        for tag in [2, 3] {
            let mut lie = vec![tag];
            lie.extend(u64::MAX.to_le_bytes());
            assert_eq!(Information::from_essence(&lie), None);
        }
        // A million nested composites.
        let nested = [&[3u8][..], &1u64.to_le_bytes()].concat().repeat(1_000_000);
        assert_eq!(Information::from_essence(&nested), None);
    }

    #[test]
    fn nesting_up_to_the_limit_is_read_back() {
        let nest = |depth| (0..depth).fold(Information::Void, |i, _| Information::Composite(vec![i]));
        let deep = nest(MAX_DEPTH);
        assert_eq!(Information::from_essence(&deep.to_essence()), Some(deep));
        assert_eq!(Information::from_essence(&nest(MAX_DEPTH + 1).to_essence()), None);
    }
}
