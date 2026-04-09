use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenRecordingPermissionStatus {
    Granted,
    Denied,
    RestartRequired,
}

pub type ScreenRecordingPermissionState = Arc<Mutex<ScreenRecordingPermissionRuntime>>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenRecordingPermissionRuntime {
    last_seen_granted: bool,
    changed_this_session: bool,
}

impl ScreenRecordingPermissionRuntime {
    pub fn new(initial_granted: bool) -> Self {
        Self {
            last_seen_granted: initial_granted,
            changed_this_session: false,
        }
    }

    pub fn refresh(&mut self, current_granted: bool) -> ScreenRecordingPermissionStatus {
        if current_granted != self.last_seen_granted {
            self.changed_this_session = true;
            self.last_seen_granted = current_granted;
        }

        self.status_from_current(current_granted)
    }

    pub fn mark_restart_required(&mut self) -> ScreenRecordingPermissionStatus {
        self.changed_this_session = true;
        self.last_seen_granted = true;
        ScreenRecordingPermissionStatus::RestartRequired
    }

    fn status_from_current(&self, current_granted: bool) -> ScreenRecordingPermissionStatus {
        if !current_granted {
            ScreenRecordingPermissionStatus::Denied
        } else if self.changed_this_session {
            ScreenRecordingPermissionStatus::RestartRequired
        } else {
            ScreenRecordingPermissionStatus::Granted
        }
    }
}

pub fn screen_recording_denied_message() -> &'static str {
    "Screen Recording permission is not granted. Allow EchoLens in System Settings -> Privacy & Security -> Screen Recording. If you just enabled it, restart EchoLens before trying system audio capture again."
}

pub fn screen_recording_restart_required_message() -> &'static str {
    "Screen Recording permission is granted, but macOS will not apply it to the current EchoLens process until the app restarts. Restart EchoLens and try again."
}

pub fn refresh_screen_recording_status(
    state: &ScreenRecordingPermissionState,
) -> Result<ScreenRecordingPermissionStatus, String> {
    let current_granted = current_screen_recording_access_granted();
    let mut permission = lock_state(state)?;
    let mut status = permission.refresh(current_granted);

    if current_granted
        && !matches!(status, ScreenRecordingPermissionStatus::RestartRequired)
        && matches!(
            shareable_content_probe(),
            ShareableContentProbe::Unavailable
        )
    {
        status = permission.mark_restart_required();
    }

    Ok(status)
}

pub fn request_screen_recording_status(
    state: &ScreenRecordingPermissionState,
) -> Result<ScreenRecordingPermissionStatus, String> {
    request_screen_recording_access();
    refresh_screen_recording_status(state)
}

pub fn ensure_screen_recording_ready(state: &ScreenRecordingPermissionState) -> Result<(), String> {
    match refresh_screen_recording_status(state)? {
        ScreenRecordingPermissionStatus::Granted => Ok(()),
        ScreenRecordingPermissionStatus::Denied => {
            let status = request_screen_recording_status(state)?;
            match status {
                ScreenRecordingPermissionStatus::Granted => Ok(()),
                ScreenRecordingPermissionStatus::Denied => {
                    Err(screen_recording_denied_message().to_string())
                }
                ScreenRecordingPermissionStatus::RestartRequired => {
                    Err(screen_recording_restart_required_message().to_string())
                }
            }
        }
        ScreenRecordingPermissionStatus::RestartRequired => {
            Err(screen_recording_restart_required_message().to_string())
        }
    }
}

fn lock_state(
    state: &ScreenRecordingPermissionState,
) -> Result<std::sync::MutexGuard<'_, ScreenRecordingPermissionRuntime>, String> {
    state
        .lock()
        .map_err(|error| format!("Screen recording permission lock poisoned: {error}"))
}

#[cfg(target_os = "macos")]
pub fn current_screen_recording_access_granted() -> bool {
    core_graphics::access::ScreenCaptureAccess::default().preflight()
}

#[cfg(not(target_os = "macos"))]
pub fn current_screen_recording_access_granted() -> bool {
    true
}

#[cfg(target_os = "macos")]
fn request_screen_recording_access() {
    let _ = core_graphics::access::ScreenCaptureAccess::default().request();
}

#[cfg(not(target_os = "macos"))]
fn request_screen_recording_access() {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ShareableContentProbe {
    Ready,
    NoDisplays,
    Unavailable,
}

#[cfg(target_os = "macos")]
fn shareable_content_probe() -> ShareableContentProbe {
    use screencapturekit::prelude::*;

    match SCShareableContent::get() {
        Ok(content) => {
            if content.displays().into_iter().next().is_some() {
                ShareableContentProbe::Ready
            } else {
                ShareableContentProbe::NoDisplays
            }
        }
        Err(_) => ShareableContentProbe::Unavailable,
    }
}

#[cfg(not(target_os = "macos"))]
fn shareable_content_probe() -> ShareableContentProbe {
    ShareableContentProbe::Ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_is_granted_when_access_has_not_changed() {
        let mut state = ScreenRecordingPermissionRuntime::new(true);

        assert_eq!(
            state.refresh(true),
            ScreenRecordingPermissionStatus::Granted
        );
    }

    #[test]
    fn status_is_denied_when_access_is_missing() {
        let mut state = ScreenRecordingPermissionRuntime::new(false);

        assert_eq!(
            state.refresh(false),
            ScreenRecordingPermissionStatus::Denied
        );
    }

    #[test]
    fn granting_access_after_launch_requires_restart() {
        let mut state = ScreenRecordingPermissionRuntime::new(false);

        assert_eq!(
            state.refresh(true),
            ScreenRecordingPermissionStatus::RestartRequired
        );
    }

    #[test]
    fn restoring_access_after_revocation_requires_restart() {
        let mut state = ScreenRecordingPermissionRuntime::new(true);

        assert_eq!(
            state.refresh(false),
            ScreenRecordingPermissionStatus::Denied
        );
        assert_eq!(
            state.refresh(true),
            ScreenRecordingPermissionStatus::RestartRequired
        );
    }

    #[test]
    fn explicit_restart_marker_is_sticky() {
        let mut state = ScreenRecordingPermissionRuntime::new(true);

        assert_eq!(
            state.mark_restart_required(),
            ScreenRecordingPermissionStatus::RestartRequired
        );
        assert_eq!(
            state.refresh(true),
            ScreenRecordingPermissionStatus::RestartRequired
        );
    }
}
