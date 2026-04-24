use crate::types::AppConfig;
use std::io::Write;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn load(path: &PathBuf) -> Result<AppConfig, ConfigError> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let data = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&data)?)
}

fn validate_config(config: &AppConfig) -> Result<(), ConfigError> {
    if config.chunk_ms == 0 || config.chunk_ms > 5000 {
        return Err(ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("chunk_ms must be between 1 and 5000, got {}", config.chunk_ms),
        )));
    }
    if config.max_end_silence_ms == 0 || config.max_end_silence_ms > 60000 {
        return Err(ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "max_end_silence_ms must be between 1 and 60000, got {}",
                config.max_end_silence_ms
            ),
        )));
    }
    Ok(())
}

pub fn save(path: &PathBuf, config: &AppConfig) -> Result<(), ConfigError> {
    validate_config(config)?;

    let mut config = config.clone();
    config.caption_style.sanitize();

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));

    std::fs::create_dir_all(parent)?;

    let json = serde_json::to_string_pretty(&config)?;

    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(json.as_bytes())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = file.as_file().metadata()?.permissions();
        perms.set_mode(0o600);
        file.as_file().set_permissions(perms)?;
    }

    file.as_file().sync_all()?;

    file.into_temp_path()
        .persist(path)
        .map_err(|error| ConfigError::Io(error.error))?;

    #[cfg(unix)]
    {
        let dir = std::fs::File::open(parent)?;
        dir.sync_all()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn test_path(name: &str) -> PathBuf {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        std::env::temp_dir().join(format!(
            "echolens-{name}-{}-{}.json",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn save_and_load_round_trip() {
        let path = test_path("round-trip");

        let mut cfg = AppConfig::default();
        cfg.ui_language = "en".into();
        cfg.chunk_ms = 200;

        save(&path, &cfg).unwrap();
        let loaded = load(&path).unwrap();

        assert_eq!(loaded.ui_language, "en");
        assert_eq!(loaded.chunk_ms, 200);

        fs::remove_file(&path).ok();
    }

    #[test]
    fn load_missing_file_returns_default() {
        let path = test_path("missing");
        fs::remove_file(&path).ok();
        let cfg = load(&path).unwrap();
        assert_eq!(cfg, AppConfig::default());
    }

    #[test]
    fn save_creates_parent_directories() {
        let path = std::env::temp_dir()
            .join(format!("echolens-parent-{}", std::process::id()))
            .join(format!(
                "nested-{}",
                test_path("dir").file_stem().unwrap().to_string_lossy()
            ))
            .join("config.json");

        save(&path, &AppConfig::default()).unwrap();

        assert!(path.exists());

        fs::remove_file(&path).ok();
        if let Some(parent) = path.parent() {
            fs::remove_dir_all(parent).ok();
        }
    }

    #[test]
    fn load_malformed_json_returns_json_error() {
        let path = test_path("bad-json");
        fs::write(&path, "{not valid json").unwrap();

        let err = load(&path).unwrap_err();

        assert!(matches!(err, ConfigError::Json(_)));

        fs::remove_file(&path).ok();
    }

    #[test]
    fn save_atomically_replaces_read_only_file() {
        let path = test_path("atomic-replace");
        fs::write(&path, "old").unwrap();

        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms).unwrap();

        let mut cfg = AppConfig::default();
        cfg.ui_language = "fr".into();

        save(&path, &cfg).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.ui_language, "fr");

        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(false);
        fs::set_permissions(&path, perms).unwrap();
        fs::remove_file(&path).ok();
    }

    #[test]
    fn save_overwrites_existing_invalid_config_with_valid_json() {
        let path = test_path("overwrite-invalid");
        fs::write(&path, "{not valid json").unwrap();

        let mut cfg = AppConfig::default();
        cfg.ui_language = "ja".into();

        save(&path, &cfg).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.ui_language, "ja");

        fs::remove_file(&path).ok();
    }

    #[test]
    fn save_does_not_leave_temporary_files_next_to_config() {
        let dir = std::env::temp_dir().join(format!(
            "echolens-config-dir-{}-{}",
            std::process::id(),
            test_path("tmp-siblings")
                .file_stem()
                .unwrap()
                .to_string_lossy()
        ));
        let path = dir.join("config.json");

        save(&path, &AppConfig::default()).unwrap();
        save(&path, &AppConfig::default()).unwrap();

        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();

        assert_eq!(entries, vec!["config.json"]);

        fs::remove_file(&path).ok();
        fs::remove_dir_all(&dir).ok();
    }
}
