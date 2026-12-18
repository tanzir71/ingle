//! Encrypts the kept cookies. File layout: 12 bytes nonce, then the ChaCha20-Poly1305 text.
use crate::contracts::model::{CoreError, Result};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

const NONCE_LEN: usize = 12;

pub fn seal(key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>> {
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|_| CoreError::Vault)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let text = cipher.encrypt(Nonce::from_slice(&nonce), plain).map_err(|_| CoreError::Vault)?;
    let mut out = nonce.to_vec();
    out.extend(text);
    Ok(out)
}

pub fn unseal(key: &[u8; 32], sealed: &[u8]) -> Result<Vec<u8>> {
    if sealed.len() <= NONCE_LEN {
        return Err(CoreError::Vault);
    }
    let (nonce, text) = sealed.split_at(NONCE_LEN);
    ChaCha20Poly1305::new(Key::from_slice(key)).decrypt(Nonce::from_slice(nonce), text).map_err(|_| CoreError::Vault)
}
