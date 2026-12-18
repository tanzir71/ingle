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
