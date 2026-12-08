use crate::Error;
use std::env::{split_paths, var_os};
use std::path::PathBuf;

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn home_dir() -> Result<PathBuf, Error> {
    #[allow(deprecated)]
    std::env::home_dir().ok_or(Error::NotFound("Home"))
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn data_home() -> Result<PathBuf, Error> {
    let value = var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|x| x.is_absolute());

    match value {
        Some(v) => Ok(v),
        None => home_dir().map(|x| x.join(".local/share")),
    }
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn config_home() -> Result<PathBuf, Error> {
    let value = var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|x| x.is_absolute());

    match value {
        Some(v) => Ok(v),
        None => home_dir().map(|x| x.join(".config")),
    }
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn data_dirs() -> Vec<PathBuf> {
    var_os("XDG_DATA_DIRS")
        .map(|x| split_paths(&x).filter(|x| x.is_absolute()).collect())
        .unwrap_or_else(|| {
            vec![
                PathBuf::from("/usr/local/share/"),
                PathBuf::from("/usr/share/"),
            ]
        })
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn config_dirs() -> Vec<PathBuf> {
    var_os("XDG_CONFIG_DIRS")
        .map(|x| split_paths(&x).filter(|x| x.is_absolute()).collect())
        .unwrap_or_else(|| vec![PathBuf::from("/etc/xdg/")])
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:req:xdg.base-dirs.env-fallback]
#[inline(always)]
pub fn cache_home() -> Result<PathBuf, Error> {
    let value = var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|x| x.is_absolute());

    match value {
        Some(v) => Ok(v),
        None => home_dir().map(|x| x.join(".cache")),
    }
}

// [spec:pathos:def:xdg.base-dirs]
#[cfg(unix)]
#[derive(Debug, Clone, thiserror::Error)]
pub enum RuntimeDirError {
    #[error("XDG_RUNTIME_DIR is undefined or not an absolute path.")]
    Undefined,

    #[error("Failed to resolve metadata for XDG_RUNTIME_DIR.")]
    Metadata(#[from] std::sync::Arc<std::io::Error>),

    #[error("Invalid ownership. Requires ownership by {0}, got: {1}.")]
    InvalidOwnership(u32, u32),

    #[error("Invalid access mode. Requires 0700, got {0:o}.")]
    InvalidAccessMode(u32),
}

// [spec:pathos:def:xdg.base-dirs]
// [spec:pathos:sem:xdg.base-dirs.runtime-dir]
#[cfg(unix)]
#[inline(always)]
pub fn runtime_dir() -> Result<PathBuf, RuntimeDirError> {
    let dir = var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|x| x.is_absolute())
        .ok_or(RuntimeDirError::Undefined)?;

    use std::os::unix::fs::MetadataExt;

    let meta = std::fs::metadata(&dir).map_err(std::sync::Arc::new)?;

    let uid = unsafe { libc::getuid() };
    if meta.uid() != uid {
        return Err(RuntimeDirError::InvalidOwnership(uid, meta.uid()));
    }

    if meta.mode() != 0o700 {
        return Err(RuntimeDirError::InvalidAccessMode(meta.mode()));
    }

    Ok(dir)
}
