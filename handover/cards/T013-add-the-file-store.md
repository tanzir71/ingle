# T013: Add the file store

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T013 (build), phase 2 |
| Depends on | T012 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R5, R17 |

**Create:** `crates/core/tests/store.rs`

**Modify:** `crates/core/src/store.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T013`):

1. `cargo test --locked -p ingle-core --test store` -> exit 0, output contains `test result: ok. 6 passed`
<!-- END GENERATED SCOPE -->

## Goal

The library and the kept cookies are saved so that a crash or a full disk never destroys them.

## Context

Implements the port `Store` from the contracts. Uses `vault` from T012.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/store.rs` holds only its first doc comment line.

## Steps

1. Create `crates/core/tests/store.rs` with exactly this content:

```rust
use ingle_core::contracts::engine::Store;
use ingle_core::contracts::model::{KeptCookie, Library, Workspace};
use ingle_core::store::FileStore;
use std::fs;

const KEY: Option<[u8; 32]> = Some([3; 32]);

fn library(name: &str) -> Library {
    Library { workspaces: vec![Workspace { id: "w1".into(), name: name.into() }], ..Library::default() }
}

fn cookie() -> KeptCookie {
    KeptCookie {
        name: "sid".into(),
        value: "secret-value".into(),
        domain: "a.com".into(),
        path: "/".into(),
        secure: true,
        http_only: true,
        same_site: "Lax".into(),
    }
}

#[test]
fn starts_empty_and_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert_eq!(store.load().unwrap(), Library::default());
    store.save(&library("Work")).unwrap();
    store.save(&library("Home")).unwrap();
    assert_eq!(store.load().unwrap(), library("Home"));
    assert!(!dir.path().join("library.tmp").exists());
}

#[test]
fn falls_back_to_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    store.save(&library("Work")).unwrap();
    store.save(&library("Home")).unwrap();
    fs::write(dir.path().join("library.json"), "{ broken").unwrap();
    assert_eq!(store.load().unwrap(), library("Work"));
}

#[test]
fn two_broken_files_are_an_error_not_an_empty_library() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    fs::write(dir.path().join("library.json"), "{").unwrap();
    fs::write(dir.path().join("library.bak"), "{").unwrap();
    assert!(store.load().is_err());
}

#[test]
fn unknown_and_missing_fields_are_accepted() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("library.json"), r#"{"version":1,"future":true}"#).unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert_eq!(store.load().unwrap(), Library::default());
}

#[test]
fn cookies_are_encrypted_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert!(store.load_cookies("p1").unwrap().is_empty());
    store.save_cookies("p1", &[cookie()]).unwrap();
    assert_eq!(store.load_cookies("p1").unwrap(), vec![cookie()]);
    let raw = fs::read(dir.path().join("cookies").join("p1.bin")).unwrap();
    assert!(!raw.windows(6).any(|w| w == b"secret"));
    store.forget_cookies("p1").unwrap();
    assert!(store.load_cookies("p1").unwrap().is_empty());
    store.forget_cookies("p1").unwrap();
}

#[test]
fn without_a_key_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), None).unwrap();
    store.save_cookies("p1", &[cookie()]).unwrap();
    assert!(store.load_cookies("p1").unwrap().is_empty());
    assert_eq!(fs::read_dir(dir.path().join("cookies")).unwrap().count(), 0);
}
```

2. Replace the content of `crates/core/src/store.rs` with exactly this content:

```rust
//! Saves the library as JSON and the kept cookies as encrypted files.
use crate::contracts::engine::Store;
use crate::contracts::model::{CoreError, KeptCookie, Library, Result};
use crate::vault;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct FileStore {
    dir: PathBuf,
    /// None when the system has no keychain: cookies are then never written.
    key: Option<[u8; 32]>,
}

impl FileStore {
    pub fn new(dir: impl Into<PathBuf>, key: Option<[u8; 32]>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(dir.join("cookies"))?;
        Ok(FileStore { dir, key })
    }

    fn cookie_path(&self, profile: &str) -> PathBuf {
        self.dir.join("cookies").join(format!("{profile}.bin"))
    }
}

fn write_safely(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if path.exists() {
        fs::copy(path, path.with_extension("bak"))?;
    }
    fs::rename(&temp, path)?;
    Ok(())
}

impl Store for FileStore {
    fn load(&self) -> Result<Library> {
        let main = self.dir.join("library.json");
        if !main.exists() && !main.with_extension("bak").exists() {
            return Ok(Library::default());
        }
        for path in [main.clone(), main.with_extension("bak")] {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(library) = serde_json::from_str(&text) {
                    return Ok(library);
                }
            }
        }
        Err(CoreError::BadSetup)
    }

    fn save(&self, library: &Library) -> Result<()> {
        let text = serde_json::to_vec_pretty(library).map_err(|_| CoreError::BadSetup)?;
        write_safely(&self.dir.join("library.json"), &text)
    }

    fn load_cookies(&self, profile: &str) -> Result<Vec<KeptCookie>> {
        let path = self.cookie_path(profile);
        let Some(key) = &self.key else {
            return Ok(vec![]);
        };
        if !path.exists() {
            return Ok(vec![]);
        }
        let plain = vault::unseal(key, &fs::read(path)?)?;
        serde_json::from_slice(&plain).map_err(|_| CoreError::Vault)
    }

    fn save_cookies(&self, profile: &str, cookies: &[KeptCookie]) -> Result<()> {
        let Some(key) = &self.key else {
            return Ok(());
        };
        let plain = serde_json::to_vec(cookies).map_err(|_| CoreError::Vault)?;
        let sealed = vault::seal(key, &plain)?;
        let path = self.cookie_path(profile);
        let temp = path.with_extension("tmp");
        fs::write(&temp, sealed)?;
        fs::rename(temp, path)?;
        Ok(())
    }

    fn forget_cookies(&self, profile: &str) -> Result<()> {
        let path = self.cookie_path(profile);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: starts empty and round trips. (test: "starts_empty_and_round_trips")
- THE SYSTEM SHALL hold this rule: falls back to the backup. (test: "falls_back_to_the_backup")
- THE SYSTEM SHALL hold this rule: two broken files are an error not an empty library. (test: "two_broken_files_are_an_error_not_an_empty_library")
- THE SYSTEM SHALL hold this rule: unknown and missing fields are accepted. (test: "unknown_and_missing_fields_are_accepted")
- THE SYSTEM SHALL hold this rule: cookies are encrypted on disk. (test: "cookies_are_encrypted_on_disk")
- THE SYSTEM SHALL hold this rule: without a key nothing is written. (test: "without_a_key_nothing_is_written")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T013`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T013`

The last line must be `GATE PASS T013`. If it is `GATE FAIL T013 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T013 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. It protects the data of the user.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T013`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T013: Add the file store
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
