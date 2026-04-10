#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSNormalWindowLevel, NSScreenSaverWindowLevel, NSWindow, NSWindowCollectionBehavior,
};

#[cfg(target_os = "macos")]
fn with_ns_window_on_main_thread<R, F>(
    window: &tauri::WebviewWindow<R>,
    action: &'static str,
    f: F,
) -> Result<(), String>
where
    R: tauri::Runtime,
    F: FnOnce(&NSWindow) -> Result<(), String> + Send + 'static,
{
    // AppKit window mutations must run on the main thread or macOS aborts the process.
    let dispatch_window = window.clone();
    let native_window = window.clone();
    let label = native_window.label().to_string();
    let (tx, rx) = std::sync::mpsc::channel();

    dispatch_window
        .run_on_main_thread(move || {
            let result = (|| {
                let ns_window = native_window
                    .ns_window()
                    .map_err(|error| {
                        format!("Failed to get NSWindow for '{label}' while {action}: {error}")
                    })? as *mut NSWindow;
                let ns_window = unsafe {
                    ns_window.as_ref().ok_or_else(|| {
                        format!("NSWindow pointer was null for '{label}' while {action}")
                    })?
                };

                f(ns_window)
            })();

            let _ = tx.send(result);
        })
        .map_err(|error| format!("Failed to schedule {action} on main thread: {error}"))?;

    rx.recv()
        .map_err(|_| format!("Failed to receive main-thread result while {action}"))?
}

#[cfg(target_os = "macos")]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    enabled: bool,
) -> Result<(), String> {
    with_ns_window_on_main_thread(window, "updating fullscreen auxiliary behavior", move |ns_window| {
        let mut behavior = ns_window.collectionBehavior();
        if enabled {
            behavior |= NSWindowCollectionBehavior::CanJoinAllSpaces;
            behavior |= NSWindowCollectionBehavior::Stationary;
            behavior |= NSWindowCollectionBehavior::FullScreenAuxiliary;
            behavior |= NSWindowCollectionBehavior::FullScreenDisallowsTiling;
        } else {
            behavior &= !NSWindowCollectionBehavior::CanJoinAllSpaces;
            behavior &= !NSWindowCollectionBehavior::Stationary;
            behavior &= !NSWindowCollectionBehavior::FullScreenAuxiliary;
            behavior &= !NSWindowCollectionBehavior::FullScreenDisallowsTiling;
        }
        ns_window.setCollectionBehavior(behavior);

        Ok(())
    })
}

#[cfg(target_os = "macos")]
pub fn set_overlay_window_level<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    enabled: bool,
) -> Result<(), String> {
    with_ns_window_on_main_thread(window, "updating window level", move |ns_window| {
        let level = if enabled {
            NSScreenSaverWindowLevel
        } else {
            NSNormalWindowLevel
        };
        ns_window.setLevel(level);

        Ok(())
    })
}

#[cfg(target_os = "macos")]
pub fn order_window_front<R: tauri::Runtime>(window: &tauri::WebviewWindow<R>) -> Result<(), String> {
    with_ns_window_on_main_thread(window, "bringing window to front", |ns_window| {
        ns_window.orderFrontRegardless();
        Ok(())
    })
}

#[cfg(not(target_os = "macos"))]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
    _enabled: bool,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_overlay_window_level<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
    _enabled: bool,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn order_window_front<R: tauri::Runtime>(_window: &tauri::WebviewWindow<R>) -> Result<(), String> {
    Ok(())
}
