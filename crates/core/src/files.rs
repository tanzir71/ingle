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
