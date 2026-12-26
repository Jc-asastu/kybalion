// ============================================================================
// KNOWN ANSWERS
//
// tests/kat.txt was written by a separate Python program (tests/reference.py).
// The same file is checked on every platform:
//
//   cargo test --test kat
//   cargo test --release --test kat
//   wasm-pack test --node -- --test kat
// ============================================================================

use hermetic::composition::from_hex;
use hermetic::composition::hermetic_hash::hermetic_hash;
use hermetic::composition::magnum_opus::{encipher, open, seal};

#[cfg_attr(not(target_arch = "wasm32"), test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
fn known_answers() {
    let (mut hashes, mut ciphers) = (0, 0);
    for line in include_str!("kat.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.split(' ');
        let name = fields.next().unwrap();
        let fields: Vec<Vec<u8>> = fields
            .map(|f| if f == "-" { vec![] } else { from_hex(f).unwrap() })
            .collect();
        match (name, &fields[..]) {
            ("hash", [message, digest]) => {
                assert_eq!(hermetic_hash(message)[..], digest[..], "{line}");
                hashes += 1;
            }
            ("cipher", [key, intent, nonce, plaintext, ciphertext, tag]) => {
                let nonce = nonce[..].try_into().unwrap();
                assert_eq!(&encipher(key, intent, nonce, plaintext), ciphertext, "{line}");
                let sealed = [&ciphertext[..], tag].concat();
                assert_eq!(seal(key, intent, nonce, plaintext), sealed, "{line}");
                assert_eq!(
                    open(key, intent, nonce, &sealed).as_ref(),
                    Some(plaintext),
                    "{line}"
                );
                ciphers += 1;
            }
            _ => panic!("cannot read: {line}"),
        }
    }
    assert_eq!((hashes, ciphers), (12, 13));
}
