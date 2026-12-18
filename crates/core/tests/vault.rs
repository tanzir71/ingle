use ingle_core::vault::{seal, unseal};

const KEY: [u8; 32] = [7; 32];

#[test]
fn round_trip() {
    let sealed = seal(&KEY, b"cookie").unwrap();
    assert_eq!(unseal(&KEY, &sealed).unwrap(), b"cookie");
    assert!(!sealed.windows(6).any(|w| w == b"cookie"));
}

#[test]
fn same_text_never_looks_the_same() {
    assert_ne!(seal(&KEY, b"x").unwrap(), seal(&KEY, b"x").unwrap());
}

#[test]
fn wrong_key_or_changed_bytes_fail() {
    let mut sealed = seal(&KEY, b"cookie").unwrap();
    assert!(unseal(&[8; 32], &sealed).is_err());
    let last = sealed.len() - 1;
    sealed[last] ^= 1;
    assert!(unseal(&KEY, &sealed).is_err());
    assert!(unseal(&KEY, &[1, 2, 3]).is_err());
}
