#[cfg(target_os = "macos")]
use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

#[cfg(target_os = "macos")]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    enabled: bool,
) -> Result<(), String> {
    let ns_window = window
        .ns_window()
        .map_err(|error| format!("Failed to get NSWindow: {error}"))?
        as *mut NSWindow;
    let ns_window = unsafe {
        ns_window
            .as_ref()
            .ok_or("NSWindow pointer was null".to_string())?
    };

    let mut behavior = ns_window.collectionBehavior();
    if enabled {
        behavior |= NSWindowCollectionBehavior::CanJoinAllSpaces;
        behavior |= NSWindowCollectionBehavior::FullScreenAuxiliary;
    } else {
        behavior &= !NSWindowCollectionBehavior::CanJoinAllSpaces;
        behavior &= !NSWindowCollectionBehavior::FullScreenAuxiliary;
    }
    ns_window.setCollectionBehavior(behavior);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
    _enabled: bool,
) -> Result<(), String> {
    Ok(())
}
