pub mod platform;
pub mod processor;
pub mod vad;

use crate::types::AppConfig;
use tokio::sync::mpsc;

pub type PcmSender = mpsc::Sender<Vec<u8>>;

/// Starts audio capture on the platform-appropriate backend.
/// Sends raw PCM i16 bytes (little-endian) to `tx` at the configured chunk rate.
/// Returns a handle that can stop capture via `stop()`.
pub async fn start_capture(
    config: &AppConfig,
    tx: PcmSender,
) -> Result<Box<dyn CaptureHandle>, String> {
    if config.vad_enabled {
        let (raw_tx, mut raw_rx) = mpsc::channel::<Vec<u8>>(64);

        std::thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    tracing::error!("Failed to create VAD runtime: {error}");
                    return;
                }
            };

            let local = tokio::task::LocalSet::new();
            local.block_on(&runtime, async move {
                let mut vad = match vad::VadFilter::new() {
                    Ok(vad) => vad,
                    Err(error) => {
                        tracing::error!("Failed to initialize VAD filter: {error}");
                        return;
                    }
                };

                while let Some(bytes) = raw_rx.recv().await {
                    if let Some(filtered) = vad.filter(&bytes) {
                        let _ = tx.send(filtered).await;
                    }
                }
            });
        });

        platform::start(config, raw_tx).await
    } else {
        platform::start(config, tx).await
    }
}

pub trait CaptureHandle {
    fn stop(&self);
}
