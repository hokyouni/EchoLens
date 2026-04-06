use crate::audio::{CaptureHandle, PcmSender};
use crate::types::AppConfig;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

pub async fn start(config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    #[cfg(target_os = "windows")]
    {
        return windows::start(config, tx).await;
    }

    #[cfg(target_os = "macos")]
    {
        return macos::start(config, tx).await;
    }

    #[cfg(target_os = "linux")]
    {
        return linux::start(config, tx).await;
    }

    #[allow(unreachable_code)]
    Err("Unsupported platform".into())
}
