//! XDG Base Directory Specification resolution (`XDG_DATA_HOME`,
//! `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_RUNTIME_DIR`, `XDG_DATA_DIRS`,
//! and `XDG_CONFIG_DIRS`).

use std::env::{split_paths, var_os};
use std::ffi::OsString;
use std::path::PathBuf;
#[cfg(unix)]
use std::sync::Arc;

use crate::{AbsolutePathBuf, AbsolutePathBufExt, Error};

fn resolve_xdg_home(
    var: Option<OsString>,
    fallback_subpath: &str,
) -> Result<AbsolutePathBuf, Error> {
    if let Some(raw) = var
        && !raw.is_empty()
        && let Ok(abs) = PathBuf::from(raw).into_absolute_path_buf()
    {
        return Ok(abs);
    }
    home_dir()?
        .join_relative(fallback_subpath)
        .map_err(Error::from)
}

fn resolve_xdg_dirs(var: Option<OsString>, defaults: &[&str]) -> Vec<AbsolutePathBuf> {
    if let Some(raw) = var
        && !raw.is_empty()
    {
        let valid: Vec<AbsolutePathBuf> = split_paths(&raw)
            .filter_map(|p| p.into_absolute_path_buf().ok())
            .collect();
        if !valid.is_empty() {
            return valid;
        }
    }
    defaults
        .iter()
        .filter_map(|p| PathBuf::from(p).into_absolute_path_buf().ok())
        .collect()
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn home_dir() -> Result<AbsolutePathBuf, Error> {
    #[allow(deprecated)]
    std::env::home_dir()
        .and_then(|p| p.into_absolute_path_buf().ok())
        .ok_or(Error::NotFound("Home"))
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn data_home() -> Result<AbsolutePathBuf, Error> {
    resolve_xdg_home(var_os("XDG_DATA_HOME"), ".local/share")
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn config_home() -> Result<AbsolutePathBuf, Error> {
    resolve_xdg_home(var_os("XDG_CONFIG_HOME"), ".config")
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn data_dirs() -> Vec<AbsolutePathBuf> {
    resolve_xdg_dirs(var_os("XDG_DATA_DIRS"), &["/usr/local/share", "/usr/share"])
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn config_dirs() -> Vec<AbsolutePathBuf> {
    resolve_xdg_dirs(var_os("XDG_CONFIG_DIRS"), &["/etc/xdg"])
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:req:xdg.base-dirs.env-fallback+1]
#[inline(always)]
pub fn cache_home() -> Result<AbsolutePathBuf, Error> {
    resolve_xdg_home(var_os("XDG_CACHE_HOME"), ".cache")
}

// [spec:pathos:def:xdg.base-dirs+1]
#[cfg(unix)]
#[non_exhaustive]
#[derive(Debug, Clone, thiserror::Error)]
pub enum RuntimeDirError {
    #[error("XDG_RUNTIME_DIR is undefined or not an absolute path.")]
    Undefined,

    #[error("XDG_RUNTIME_DIR does not refer to a directory.")]
    NotADirectory,

    #[error("Failed to resolve metadata for XDG_RUNTIME_DIR.")]
    Metadata(#[from] Arc<std::io::Error>),

    #[error("Invalid ownership. Requires ownership by {0}, got: {1}.")]
    InvalidOwnership(u32, u32),

    #[error("Invalid access mode. Requires 0700, got {0:04o}.")]
    InvalidAccessMode(u32),
}

#[cfg(unix)]
fn validate_runtime_dir(raw: Option<OsString>) -> Result<AbsolutePathBuf, RuntimeDirError> {
    use std::os::unix::fs::MetadataExt;

    let dir = raw
        .filter(|s| !s.is_empty())
        .and_then(|x| PathBuf::from(x).into_absolute_path_buf().ok())
        .ok_or(RuntimeDirError::Undefined)?;

    let meta = std::fs::metadata(dir.to_path()).map_err(Arc::new)?;
    if !meta.is_dir() {
        return Err(RuntimeDirError::NotADirectory);
    }

    let uid = unsafe { libc::getuid() };
    if meta.uid() != uid {
        return Err(RuntimeDirError::InvalidOwnership(uid, meta.uid()));
    }

    let mode = meta.mode() & 0o777;
    if mode != 0o700 {
        return Err(RuntimeDirError::InvalidAccessMode(mode));
    }

    Ok(dir)
}

// [spec:pathos:def:xdg.base-dirs+1]
// [spec:pathos:sem:xdg.base-dirs.runtime-dir+1]
#[cfg(unix)]
#[inline(always)]
pub fn runtime_dir() -> Result<AbsolutePathBuf, RuntimeDirError> {
    validate_runtime_dir(var_os("XDG_RUNTIME_DIR"))
}

#[cfg(all(test, unix))]
pub(crate) mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::Mutex;

    pub(crate) static ENV_LOCK: Mutex<()> = Mutex::new(());

    // [spec:pathos:def:xdg.base-dirs+1/test]
    // [spec:pathos:req:xdg.base-dirs.env-fallback+1/test]
    #[test]
    fn env_fallback_and_empty_dirs_handling() {
        let _guard = ENV_LOCK.lock().unwrap();
        let home = home_dir().unwrap();

        assert_eq!(
            resolve_xdg_home(Some(OsString::from("/custom/data")), ".local/share").unwrap(),
            PathBuf::from("/custom/data")
                .into_absolute_path_buf()
                .unwrap()
        );
        assert_eq!(
            resolve_xdg_home(Some(OsString::from("")), ".local/share").unwrap(),
            home.join_relative(".local/share").unwrap()
        );
        assert_eq!(
            resolve_xdg_home(Some(OsString::from("relative/path")), ".config").unwrap(),
            home.join_relative(".config").unwrap()
        );
        assert_eq!(
            resolve_xdg_home(Some(OsString::from("/abs/../bad")), ".cache").unwrap(),
            home.join_relative(".cache").unwrap()
        );

        let default_data = vec![
            PathBuf::from("/usr/local/share")
                .into_absolute_path_buf()
                .unwrap(),
            PathBuf::from("/usr/share")
                .into_absolute_path_buf()
                .unwrap(),
        ];
        assert_eq!(
            resolve_xdg_dirs(None, &["/usr/local/share", "/usr/share"]),
            default_data
        );
        assert_eq!(
            resolve_xdg_dirs(
                Some(OsString::from("")),
                &["/usr/local/share", "/usr/share"]
            ),
            default_data
        );
        assert_eq!(
            resolve_xdg_dirs(
                Some(OsString::from("rel1:rel2")),
                &["/usr/local/share", "/usr/share"]
            ),
            default_data
        );
        assert_eq!(
            resolve_xdg_dirs(Some(OsString::from("/a:rel:/b")), &["/etc/xdg"]),
            vec![
                PathBuf::from("/a").into_absolute_path_buf().unwrap(),
                PathBuf::from("/b").into_absolute_path_buf().unwrap(),
            ]
        );

        let prev = var_os("XDG_DATA_HOME");
        // SAFETY: serialized under ENV_LOCK in this test process.
        unsafe { std::env::set_var("XDG_DATA_HOME", "/tmp/pathos-xdg-test-1") };
        assert_eq!(
            data_home().unwrap().to_path(),
            Path::new("/tmp/pathos-xdg-test-1")
        );
        unsafe { std::env::set_var("XDG_DATA_HOME", "/tmp/pathos-xdg-test-2") };
        assert_eq!(
            data_home().unwrap().to_path(),
            Path::new("/tmp/pathos-xdg-test-2")
        );
        match prev {
            Some(v) => unsafe { std::env::set_var("XDG_DATA_HOME", v) },
            None => unsafe { std::env::remove_var("XDG_DATA_HOME") },
        }

        assert!(!data_dirs().is_empty());
        assert!(!config_dirs().is_empty());
        assert!(config_home().is_ok());
        assert!(cache_home().is_ok());
    }

    // [spec:pathos:sem:xdg.base-dirs.runtime-dir+1/test]
    #[test]
    fn runtime_dir_validates_type_mode_and_errors() {
        use std::os::unix::fs::PermissionsExt;

        assert!(matches!(
            validate_runtime_dir(None),
            Err(RuntimeDirError::Undefined)
        ));
        assert!(matches!(
            validate_runtime_dir(Some(OsString::from(""))),
            Err(RuntimeDirError::Undefined)
        ));
        assert!(matches!(
            validate_runtime_dir(Some(OsString::from("relative"))),
            Err(RuntimeDirError::Undefined)
        ));

        let tmp = tempfile::tempdir().unwrap();
        let file_path = tmp.path().join("not-a-dir");
        std::fs::write(&file_path, b"").unwrap();
        assert!(matches!(
            validate_runtime_dir(Some(file_path.into_os_string())),
            Err(RuntimeDirError::NotADirectory)
        ));

        let dir_path = tmp.path().join("rt");
        std::fs::create_dir(&dir_path).unwrap();
        std::fs::set_permissions(&dir_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            validate_runtime_dir(Some(dir_path.as_os_str().to_os_string())),
            Err(RuntimeDirError::InvalidAccessMode(0o755))
        ));

        std::fs::set_permissions(&dir_path, std::fs::Permissions::from_mode(0o700)).unwrap();
        let ok = validate_runtime_dir(Some(dir_path.as_os_str().to_os_string())).unwrap();
        assert_eq!(ok.to_path(), dir_path.as_path());

        let ownership = RuntimeDirError::InvalidOwnership(501, 0);
        assert_eq!(
            format!("{ownership}"),
            "Invalid ownership. Requires ownership by 501, got: 0."
        );
    }
}
