//! What pages and sign-in windows have in common.
use ingle_core::files::Folders;
use ingle_core::mailbox::Mailbox;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Same string for every page: WebView2 refuses to share a folder between different settings.
/// Leaving out `msSmartScreenProtection` keeps SmartScreen on.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI";

/// Facts the page callbacks need without asking the director.
#[derive(Clone)]
pub struct Shared {
    pub mailbox: Mailbox,
    pub folders: Folders,
    pub links_in_browser: Arc<AtomicBool>,
}

/// Applies the settings every page and every sign-in window shares.
macro_rules! common_settings {
    ($builder:expr, $shared:expr, $profile:expr) => {{
        #[allow(unused_mut)]
        let mut b = $builder
            .additional_browser_args($crate::shared::BROWSER_ARGS)
            .data_directory($shared.folders.pages($profile))
            .disable_drag_drop_handler()
            .zoom_hotkeys_enabled(true);
        // WebView2 requires matching options for every window using this profile.
        // The privileged shell has its own directory and never uses these options.
        #[cfg(windows)]
        {
            b = b.browser_extensions_enabled(true);
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(bytes) = ingle_core::files::profile_bytes($profile) {
            b = b.profile_identifier(bytes);
        }
        b
    }};
}
pub(crate) use common_settings;
