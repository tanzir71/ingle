# T012: Add the encryption of kept cookies

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T012 (build), phase 2 |
| Depends on | T011 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R5 |

**Create:** `crates/core/tests/vault.rs`

**Modify:** `crates/core/src/vault.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T012`):

1. `cargo test --locked -p ingle-core --test vault` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

Kept cookies can be sealed and opened with a 32 byte key.

## Context

Used by the store in T013.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/vault.rs` holds only its first doc comment line.

## Steps

1. Create `crates/core/tests/vault.rs` with exactly this content:

```rust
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
```

2. Replace the content of `crates/core/src/vault.rs` with exactly this content:

```rust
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
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: round trip. (test: "round_trip")
- THE SYSTEM SHALL hold this rule: same text never looks the same. (test: "same_text_never_looks_the_same")
- THE SYSTEM SHALL hold this rule: wrong key or changed bytes fail. (test: "wrong_key_or_changed_bytes_fail")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T012`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T012`

The last line must be `GATE PASS T012`. If it is `GATE FAIL T012 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T012 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. It protects the data of the user.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T012`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T012: Add the encryption of kept cookies
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
