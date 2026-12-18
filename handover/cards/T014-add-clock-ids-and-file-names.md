# T014: Add clock, ids and file names

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T014 (build), phase 2 |
| Depends on | T013 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2 |

**Create:** `crates/core/tests/env.rs`, `crates/core/tests/files.rs`

**Modify:** `crates/core/src/env.rs`, `crates/core/src/files.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T014`):

1. `cargo test --locked -p ingle-core --test env` -> exit 0, output contains `test result: ok. 1 passed`
2. `cargo test --locked -p ingle-core --test files` -> exit 0, output contains `test result: ok. 2 passed`
<!-- END GENERATED SCOPE -->

## Goal

The core has a real clock, random ids, the folder layout and safe download names.

## Context

The host uses these from T023 on.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/env.rs` holds only its first doc comment line.
`crates/core/src/files.rs` holds only its first doc comment line.

## Steps

1. Create `crates/core/tests/env.rs` with exactly this content:

```rust
use ingle_core::contracts::engine::Env;
use ingle_core::env::RealEnv;

#[test]
fn ids_are_32_hex_characters_and_differ() {
    let (a, b) = (RealEnv.new_id(), RealEnv.new_id());
    assert!(a.len() == 32 && a.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, b);
    assert!(RealEnv.now() > 1_700_000_000_000);
}
```

2. Create `crates/core/tests/files.rs` with exactly this content:

```rust
use ingle_core::files::{free_path, profile_bytes};

#[test]
fn free_path_never_overwrites_and_stays_in_the_folder() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("a.pdf"), "x").unwrap();
    assert_eq!(free_path(dir, "b.pdf"), dir.join("b.pdf"));
    assert_eq!(free_path(dir, "a.pdf"), dir.join("a (1).pdf"));
    assert_eq!(free_path(dir, "../../a.pdf"), dir.join("a (1).pdf"));
    assert_eq!(free_path(dir, ""), dir.join("download"));
}

#[test]
fn profile_bytes_needs_32_hex_characters() {
    assert_eq!(profile_bytes("000102030405060708090a0b0c0d0eff").unwrap()[15], 255);
    assert_eq!(profile_bytes("xyz"), None);
    assert_eq!(profile_bytes("zz0102030405060708090a0b0c0d0eff"), None);
}
```

3. Replace the content of `crates/core/src/env.rs` with exactly this content:

```rust
//! The real clock and real random ids.
use crate::contracts::engine::Env;
use crate::contracts::model::{Id, Ms};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RealEnv;

impl Env for RealEnv {
    fn now(&self) -> Ms {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as Ms).unwrap_or(0)
    }
    fn new_id(&self) -> Id {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).expect("the system has randomness");
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
```

4. Replace the content of `crates/core/src/files.rs` with exactly this content:

```rust
//! Folders, download names and profile numbers.
use std::path::{Path, PathBuf};

/// Where everything lives. `shell` and `web` are apart so a crash of one spares the other.
#[derive(Clone)]
pub struct Folders {
    pub root: PathBuf,
}

impl Folders {
    pub fn shell(&self) -> PathBuf {
        self.root.join("shell")
    }
    /// Windows: one folder for all pages, the profile keeps them apart.
    /// Linux: one folder per profile. macOS ignores this.
    pub fn pages(&self, profile: &str) -> PathBuf {
        if cfg!(target_os = "linux") {
            self.root.join("profiles").join(profile)
        } else {
            self.root.join("web")
        }
    }
}

/// "a.pdf", then "a (1).pdf", "a (2).pdf", until the name is free.
pub fn free_path(dir: &Path, name: &str) -> PathBuf {
    let name = Path::new(name).file_name().map(|n| n.to_string_lossy().to_string());
    let name = name.filter(|n| !n.is_empty()).unwrap_or_else(|| "download".into());
    let first = dir.join(&name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.clone(), String::new()),
    };
    (1..).map(|i| dir.join(format!("{stem} ({i}){ext}"))).find(|p| !p.exists()).expect("endless range")
}

/// Turns "0123…ef" (32 hex characters) into 16 bytes.
pub fn profile_bytes(id: &str) -> Option<[u8; 16]> {
    if id.len() != 32 || !id.is_ascii() {
        return None;
    }
    let mut out = [0u8; 16];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&id[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: ids are 32 hex characters and differ. (test: "ids_are_32_hex_characters_and_differ")
- THE SYSTEM SHALL hold this rule: free path never overwrites and stays in the folder. (test: "free_path_never_overwrites_and_stays_in_the_folder")
- THE SYSTEM SHALL hold this rule: profile bytes needs 32 hex characters. (test: "profile_bytes_needs_32_hex_characters")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T014`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T014`

The last line must be `GATE PASS T014`. If it is `GATE FAIL T014 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T014 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. It protects the data of the user.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T014`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T014: Add clock, ids and file names
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
