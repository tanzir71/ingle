//! The encryption key for kept cookies.

/// The key that protects kept cookies. Lives in the system keychain, made on first use.
/// None when the system has no keychain: Ingle then keeps no short cookies.
pub fn cookie_key() -> Option<[u8; 32]> {
    let entry = keyring::Entry::new("com.tanziro.ingle", "cookie-key").ok()?;
    match entry.get_secret() {
        Ok(bytes) => return bytes.try_into().ok(),
        Err(keyring::Error::NoEntry) => {}
        Err(_) => return None,
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).ok()?;
    entry.set_secret(&key).ok()?;
    Some(key)
}
