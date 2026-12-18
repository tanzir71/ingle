//! What differs per system: crash events, badges, deleting a profile.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::{clear_profile, set_badge, watch};
#[cfg(target_os = "macos")]
pub use macos::{clear_profile, set_badge, watch};
#[cfg(windows)]
pub use windows::{clear_profile, set_badge, watch};

/// Deletes a system profile. It may still be in use for a moment, so it tries for 10 seconds.
#[cfg(any(windows, target_os = "macos"))]
fn remove_profile_later(app: &tauri::AppHandle, profile: &str) {
    let Some(bytes) = ingle_core::files::profile_bytes(profile) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        for _ in 0..20 {
            if app.remove_profile(bytes).await.is_ok() {
                return;
            }
            let _ = tauri::async_runtime::spawn_blocking(|| {
                std::thread::sleep(std::time::Duration::from_millis(500));
            })
            .await;
        }
    });
}
