use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_deep_link::DeepLinkExt;

use crate::events::OPEN_SESSION;

/// The session id in `harbor://session/<id>`. Anything else, or an id that is not plain, is refused.
pub fn session_of(link: &str) -> Option<&str> {
    let id = link
        .strip_prefix("harbor://session/")?
        .trim_end_matches('/');
    let plain = !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    plain.then_some(id)
}

fn open(app: &AppHandle, link: &str) {
    let Some(id) = session_of(link) else { return };
    let _ = app.emit(OPEN_SESSION, id);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Links opened while Harbor is running, including ones a second launch hands over before it exits.
pub fn listen(app: &AppHandle) {
    let handle = app.clone();
    app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            open(&handle, url.as_str());
        }
    });
    // Outside an installed package nothing tells the desktop about the scheme, so it is registered on start.
    let _ = app.deep_link().register_all();
}

/// The link Harbor was started with, if any. The window asks once it is ready to act on it.
#[tauri::command]
pub fn initial_session(app: AppHandle) -> Option<String> {
    let urls = app.deep_link().get_current().ok()??;
    urls.iter()
        .find_map(|url| session_of(url.as_str()).map(str::to_string))
}

#[cfg(test)]
mod tests {
    use super::session_of;

    #[test]
    fn only_plain_session_links_are_accepted() {
        assert_eq!(session_of("harbor://session/0e2c-91AB"), Some("0e2c-91AB"));
        assert_eq!(session_of("harbor://session/abc/"), Some("abc"));
        for bad in [
            "harbor://session/",
            "harbor://session/../x",
            "harbor://session/a b",
            "harbor://other/abc",
            "https://session/abc",
        ] {
            assert_eq!(session_of(bad), None, "{bad}");
        }
    }
}
