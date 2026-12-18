//! WebView2 owns the installed extensions for each profile. All COM calls stay
//! on the webview thread. Only plain metadata leaves the completion callbacks.
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use tauri::{Manager, Webview};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2BrowserExtensionList, ICoreWebView2Profile7, ICoreWebView2_13,
};
use webview2_com::{
    take_pwstr, BrowserExtensionRemoveCompletedHandler, ProfileAddBrowserExtensionCompletedHandler,
    ProfileGetBrowserExtensionsCompletedHandler,
};
use windows_core::{Interface, HSTRING, PWSTR};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Operation {
    List,
    Add { path: String },
    Remove { id: String },
}

#[derive(Serialize)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

type Reply = Result<Vec<Extension>, String>;

#[tauri::command]
pub async fn browser_extensions(webview: Webview, app_id: String, operation: Operation) -> Reply {
    if webview.label() != "shell" {
        return Err("Only the Ingle interface can manage extensions".into());
    }
    let page = webview.get_webview(&format!("page-{app_id}")).ok_or("Open the app before managing extensions")?;
    tauri::async_runtime::spawn_blocking(move || run(&page, operation)).await.map_err(|e| e.to_string())?
}

/// Called on a worker thread, never from the UI thread.
pub fn run(page: &Webview, operation: Operation) -> Reply {
    if let Operation::Add { path } = &operation {
        let folder = std::path::Path::new(path);
        if !folder.is_absolute() || !folder.join("manifest.json").is_file() {
            return Err("Choose the unpacked extension folder containing manifest.json.".into());
        }
    }
    let (tx, rx) = channel();
    page.with_webview(move |view| {
        let result = unsafe { view.controller().CoreWebView2() }
            .and_then(|webview| webview.cast::<ICoreWebView2_13>())
            .and_then(|webview| unsafe { webview.Profile() })
            .and_then(|profile| profile.cast::<ICoreWebView2Profile7>())
            .and_then(|profile| dispatch(&profile, operation, tx.clone()));
        if let Err(e) = result {
            let _ = tx.send(Err(format!("WebView2 could not manage extensions. {e}")));
        }
    })
    .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(20))
        .map_err(|_| "Extension request timed out. Reopen App settings to check.".to_string())?
}

fn dispatch(profile: &ICoreWebView2Profile7, operation: Operation, tx: Sender<Reply>) -> windows_core::Result<()> {
    if let Operation::Add { path } = operation {
        let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |status, extension| {
            let result = status
                .map_err(|e| format!("WebView2 could not load this extension. {e}"))
                .and_then(|_| extension.map(|_| Vec::new()).ok_or_else(|| "Extension was not installed.".into()));
            let _ = tx.send(result);
            Ok(())
        }));
        return unsafe { profile.AddBrowserExtension(&HSTRING::from(path), &handler) };
    }
    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |status, list| {
        let result = status
            .map_err(|e| e.to_string())
            .and_then(|_| list.ok_or_else(|| "WebView2 returned no extension list.".to_string()))
            .and_then(|list| read_list(&list, &operation, &tx).map_err(|e| e.to_string()));
        if let Err(e) = result {
            let _ = tx.send(Err(e));
        }
        Ok(())
    }));
    unsafe { profile.GetBrowserExtensions(&handler) }
}

fn read_list(
    list: &ICoreWebView2BrowserExtensionList,
    operation: &Operation,
    tx: &Sender<Reply>,
) -> windows_core::Result<()> {
    let mut count = 0;
    let mut entries = vec![];
    unsafe { list.Count(&mut count)? };
    for index in 0..count {
        let extension = unsafe { list.GetValueAtIndex(index)? };
        let mut value = PWSTR::null();
        unsafe { extension.Id(&mut value)? };
        let id = take_pwstr(value);
        // WebView2 also enumerates its internal clipboard and PDF components.
        // Never expose them as user-installed extensions or allow removal.
        if matches!(id.as_str(), "dgiklkfkllikcanfonkcabmbdfmgleag" | "mhjfbmdgcfjbbpaeojofohoefgiehjai") {
            continue;
        }
        if let Operation::Remove { id: wanted } = operation {
            if &id == wanted {
                let tx = tx.clone();
                let handler = BrowserExtensionRemoveCompletedHandler::create(Box::new(move |status| {
                    let _ = tx.send(status.map(|_| vec![]).map_err(|e| e.to_string()));
                    Ok(())
                }));
                return unsafe { extension.Remove(&handler) };
            }
            continue;
        }
        let mut enabled = windows_core::BOOL::default();
        unsafe { extension.IsEnabled(&mut enabled)? };
        let mut value = PWSTR::null();
        unsafe { extension.Name(&mut value)? };
        entries.push(Extension { id, name: take_pwstr(value), enabled: enabled.as_bool() });
    }
    if matches!(operation, Operation::Remove { .. }) {
        let _ = tx.send(Err("This extension is no longer installed.".into()));
    } else {
        let _ = tx.send(Ok(entries));
    }
    Ok(())
}
