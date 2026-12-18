//! The encryption key for kept cookies.

/// The key that protects kept cookies. Lives in the system keychain, made on first use.
/// None when the system has no keychain: Ingle then keeps no short cookies.
pub fn cookie_key() -> Option<[u8; 32]> {
    let entry = keyring::Entry::new("com.tanziro.ingle", "cookie-key").ok()?;
    if let Ok(bytes) = entry.get_secret() {
        return bytes.try_into().ok();
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).ok()?;
    entry.set_secret(&key).ok()?;
    Some(key)
}
