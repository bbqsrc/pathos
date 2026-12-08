//! Cross-platform OS user and system directory resolution with strongly typed
//! absolute paths and portable `file:` / `container:` IRIs.
//!
//! # Quick Start
//!
//! Resolve per-application directories with [`AppDirs::user`] or
//! [`AppDirs::system`], or user base directories with [`UserDirs::new`]. Path
//! getters perform no filesystem writes; call [`AppDirs::ensure_cache_dir`] (or
//! [`AppDirs::create_all`]) when you want directories materialized on disk.
//!
//! ```
//! use pathos::{AppDirs, IriExt, UserDirs};
//!
//! let dirs = AppDirs::user("pathos-doctest")?;
//! assert!(dirs.data_dir().is_absolute());
//!
//! let iri = dirs.data_iri()?;
//! let decoded = iri.to_absolute_path_buf()?;
//! assert_eq!(&*decoded, dirs.data_dir());
//!
//! let user = UserDirs::new()?;
//! assert!(user.home_dir().is_absolute());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Platform Modules
//!
//! [`user`] and [`system`] re-export the host platform's modules. Platform
//! specifics live under `macos`, `windows`, `linux`, `ios`, `android`, and
//! `xdg` (when enabled for the target or via Cargo features).

#![deny(rust_2018_idioms)]

pub use iref;

// [spec:pathos:def:core.contract+1]
pub use crate::iri::{IriBufExt, IriExt};
// [spec:pathos:def:core.contract+1]
pub use crate::path::absolute::{
    AbsolutePath, AbsolutePathBuf, AbsolutePathBufExt, AbsolutePathExt,
};
// [spec:pathos:def:serde.portable-path]
#[cfg(feature = "serde")]
pub use crate::path::portable::PortablePath;

#[allow(unused_macros)]
macro_rules! define_app_dir_shorthands {
    () => {
        define_app_dir_shorthands!(without_iri);

        pub mod iri {
            use std::path::Path;

            use iref::IriBuf;

            use crate::Error;

            #[inline]
            pub fn app_data_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
                super::app_dirs(prefix)?.data_iri()
            }

            #[inline]
            pub fn app_config_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
                super::app_dirs(prefix)?.config_iri()
            }

            #[inline]
            pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
                super::app_dirs(prefix)?.cache_iri()
            }

            #[inline]
            pub fn app_log_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
                super::app_dirs(prefix)?.log_iri()
            }

            #[inline]
            pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
                super::app_dirs(prefix)?.temporary_iri()
            }
        }
    };
    (without_iri) => {
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct AppDirs(crate::AppDirs);

        impl AppDirs {
            #[inline]
            pub fn new<P: std::convert::AsRef<std::path::Path>>(
                prefix: P,
            ) -> Result<Self, crate::Error> {
                Ok(Self(app_dirs(prefix)?))
            }

            #[inline]
            pub fn into_inner(self) -> crate::AppDirs {
                self.0
            }
        }

        impl std::ops::Deref for AppDirs {
            type Target = crate::AppDirs;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl From<AppDirs> for crate::AppDirs {
            fn from(dirs: AppDirs) -> Self {
                dirs.0
            }
        }

        #[inline]
        pub fn app_data_dir<P: std::convert::AsRef<std::path::Path>>(
            prefix: P,
        ) -> Result<crate::AbsolutePathBuf, crate::Error> {
            Ok(app_dirs(prefix)?.data_dir().to_absolute_path_buf())
        }

        #[inline]
        pub fn app_config_dir<P: std::convert::AsRef<std::path::Path>>(
            prefix: P,
        ) -> Result<crate::AbsolutePathBuf, crate::Error> {
            Ok(app_dirs(prefix)?.config_dir().to_absolute_path_buf())
        }

        #[inline]
        pub fn app_cache_dir<P: std::convert::AsRef<std::path::Path>>(
            prefix: P,
        ) -> Result<crate::AbsolutePathBuf, crate::Error> {
            Ok(app_dirs(prefix)?.cache_dir().to_absolute_path_buf())
        }

        #[inline]
        pub fn app_log_dir<P: std::convert::AsRef<std::path::Path>>(
            prefix: P,
        ) -> Result<crate::AbsolutePathBuf, crate::Error> {
            Ok(app_dirs(prefix)?.log_dir().to_absolute_path_buf())
        }

        #[inline]
        pub fn app_temporary_dir<P: std::convert::AsRef<std::path::Path>>(
            prefix: P,
        ) -> Result<crate::AbsolutePathBuf, crate::Error> {
            Ok(app_dirs(prefix)?.temporary_dir().to_absolute_path_buf())
        }
    };
}
pub(crate) use define_app_dir_shorthands;

// [spec:pathos:req:core.contract.platform-reexports+1]
pub mod iri;
pub mod path;

// [spec:pathos:req:core.contract.platform-reexports+1]
#[cfg(any(target_os = "android", all(unix, feature = "android")))]
pub mod android;
#[cfg(any(target_os = "ios", all(target_vendor = "apple", feature = "ios")))]
pub mod ios;
#[cfg(any(
    all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    ),
    feature = "linux"
))]
pub mod linux;
#[cfg(target_vendor = "apple")]
pub mod macos;
#[cfg(windows)]
pub mod windows;
#[cfg(any(unix, feature = "xdg"))]
pub mod xdg;

// [spec:pathos:req:core.contract.platform-reexports+1]
#[cfg(target_os = "android")]
pub use android::system;
#[cfg(target_os = "ios")]
pub use ios::system;
#[cfg(all(
    unix,
    not(any(target_os = "android", target_os = "ios", target_os = "macos"))
))]
pub use linux::system;
#[cfg(target_os = "macos")]
pub use macos::system;
#[cfg(windows)]
pub use windows::system;

// [spec:pathos:req:core.contract.platform-reexports+1]
#[cfg(target_os = "android")]
pub use android::user;
#[cfg(target_os = "ios")]
pub use ios::user;
#[cfg(all(
    unix,
    not(any(target_os = "android", target_os = "ios", target_os = "macos"))
))]
pub use linux::user;
#[cfg(target_os = "macos")]
pub use macos::user;
#[cfg(windows)]
pub use windows::user;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use iref::IriBuf;

/// Unified error type returned by directory resolution and creation APIs.
// [spec:pathos:def:core.contract+1]
#[non_exhaustive]
#[derive(Clone, Debug, thiserror::Error)]
pub enum Error {
    /// The platform could not locate the requested standard directory.
    #[error("No directory found for: {0}")]
    NotFound(&'static str),

    /// Creating a directory or applying its permissions failed.
    #[error("Failed to create directory for path: '{}'", .1.display())]
    CreateDirectoryFailed(#[source] Arc<std::io::Error>, PathBuf),

    /// Converting a path to or from a portable IRI failed.
    #[error("Failed to convert path to IRI: {0}")]
    IriConversionFailed(#[from] crate::iri::Error),

    /// A resolved path or relative prefix violated absolute-path invariants.
    #[error("Path not absolute: {0}")]
    PathNotAbsolute(#[from] crate::path::absolute::TryFromError),

    /// An Android API was called before setting the application container root.
    #[error("Android container path has not been initialized")]
    ContainerNotInitialized,
}

// [spec:pathos:req:core.contract.platform-reexports+1]
pub(crate) fn ensure_dir(path: &AbsolutePath, private_mode: bool) -> Result<&AbsolutePath, Error> {
    std::fs::create_dir_all(path.to_path())
        .map_err(|e| Error::CreateDirectoryFailed(Arc::new(e), path.to_path_buf()))?;

    #[cfg(unix)]
    if private_mode {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path.to_path(), std::fs::Permissions::from_mode(0o700))
            .map_err(|e| Error::CreateDirectoryFailed(Arc::new(e), path.to_path_buf()))?;
    }

    #[cfg(not(unix))]
    let _ = private_mode;

    Ok(path)
}

pub(crate) fn validate_prefix(prefix: &Path) -> Result<&Path, Error> {
    use std::path::Component;
    if prefix
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(Error::PathNotAbsolute(
            crate::path::absolute::TryFromError::ContainsRelComponents,
        ));
    }
    Ok(prefix)
}

/// Resolved set of per-application directories (`data`, `config`, `cache`,
/// `log`, and `temporary`).
///
/// Construct via [`AppDirs::user`] or [`AppDirs::system`]. Getters return
/// borrowed [`AbsolutePath`] values without touching the filesystem; use the
/// `ensure_*` methods or [`AppDirs::create_all`] to create directories on disk.
// [spec:pathos:def:core.contract+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    data_dir: AbsolutePathBuf,
    config_dir: AbsolutePathBuf,
    cache_dir: AbsolutePathBuf,
    log_dir: AbsolutePathBuf,
    temporary_dir: AbsolutePathBuf,
}

// [spec:pathos:def:core.contract+1]
// [spec:pathos:req:core.contract.platform-reexports+1]
impl AppDirs {
    pub(crate) fn from_parts(
        data_dir: AbsolutePathBuf,
        config_dir: AbsolutePathBuf,
        cache_dir: AbsolutePathBuf,
        log_dir: AbsolutePathBuf,
        temporary_dir: AbsolutePathBuf,
    ) -> Self {
        Self {
            data_dir,
            config_dir,
            cache_dir,
            log_dir,
            temporary_dir,
        }
    }

    /// Resolves user-scoped application directories for `prefix`.
    ///
    /// Rejects absolute paths and `.` / `..` traversal components in `prefix`.
    pub fn user<P: AsRef<Path>>(prefix: P) -> Result<Self, Error> {
        let prefix = validate_prefix(prefix.as_ref())?;
        crate::user::app_dirs(prefix)
    }

    /// Resolves system-scoped application directories for `prefix`.
    ///
    /// Rejects absolute paths and `.` / `..` traversal components in `prefix`.
    pub fn system<P: AsRef<Path>>(prefix: P) -> Result<Self, Error> {
        let prefix = validate_prefix(prefix.as_ref())?;
        crate::system::app_dirs(prefix)
    }

    /// Returns the application data directory path.
    pub fn data_dir(&self) -> &AbsolutePath {
        &self.data_dir
    }

    /// Returns the application configuration directory path.
    pub fn config_dir(&self) -> &AbsolutePath {
        &self.config_dir
    }

    /// Returns the application cache directory path.
    pub fn cache_dir(&self) -> &AbsolutePath {
        &self.cache_dir
    }

    /// Returns the application log directory path.
    pub fn log_dir(&self) -> &AbsolutePath {
        &self.log_dir
    }

    /// Returns the application temporary directory path.
    pub fn temporary_dir(&self) -> &AbsolutePath {
        &self.temporary_dir
    }

    /// Creates all five application directories on disk, setting mode `0o700`
    /// on the temporary directory on Unix targets.
    pub fn create_all(&self) -> Result<(), Error> {
        ensure_dir(self.data_dir(), false)?;
        ensure_dir(self.config_dir(), false)?;
        ensure_dir(self.cache_dir(), false)?;
        ensure_dir(self.log_dir(), false)?;
        ensure_dir(self.temporary_dir(), true)?;
        Ok(())
    }

    /// Creates the data directory on disk if missing and returns its path.
    pub fn ensure_data_dir(&self) -> Result<&AbsolutePath, Error> {
        ensure_dir(self.data_dir(), false)
    }

    /// Creates the configuration directory on disk if missing and returns its path.
    pub fn ensure_config_dir(&self) -> Result<&AbsolutePath, Error> {
        ensure_dir(self.config_dir(), false)
    }

    /// Creates the cache directory on disk if missing and returns its path.
    pub fn ensure_cache_dir(&self) -> Result<&AbsolutePath, Error> {
        ensure_dir(self.cache_dir(), false)
    }

    /// Creates the log directory on disk if missing and returns its path.
    pub fn ensure_log_dir(&self) -> Result<&AbsolutePath, Error> {
        ensure_dir(self.log_dir(), false)
    }

    /// Creates the temporary directory on disk (mode `0o700` on Unix) and returns its path.
    pub fn ensure_temporary_dir(&self) -> Result<&AbsolutePath, Error> {
        ensure_dir(self.temporary_dir(), true)
    }

    /// Encodes [`AppDirs::data_dir`] as a portable `file:` or `container:` IRI.
    pub fn data_iri(&self) -> Result<IriBuf, Error> {
        Ok(self.data_dir().to_iri()?)
    }

    /// Encodes [`AppDirs::config_dir`] as a portable `file:` or `container:` IRI.
    pub fn config_iri(&self) -> Result<IriBuf, Error> {
        Ok(self.config_dir().to_iri()?)
    }

    /// Encodes [`AppDirs::cache_dir`] as a portable `file:` or `container:` IRI.
    pub fn cache_iri(&self) -> Result<IriBuf, Error> {
        Ok(self.cache_dir().to_iri()?)
    }

    /// Encodes [`AppDirs::log_dir`] as a portable `file:` or `container:` IRI.
    pub fn log_iri(&self) -> Result<IriBuf, Error> {
        Ok(self.log_dir().to_iri()?)
    }

    /// Encodes [`AppDirs::temporary_dir`] as a portable `file:` or `container:` IRI.
    pub fn temporary_iri(&self) -> Result<IriBuf, Error> {
        Ok(self.temporary_dir().to_iri()?)
    }
}

/// Resolved base user directories (`home`, `data`, and `cache`) for the
/// current platform.
// [spec:pathos:def:core.contract+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserDirs {
    home_dir: AbsolutePathBuf,
    data_dir: AbsolutePathBuf,
    cache_dir: AbsolutePathBuf,
}

// [spec:pathos:def:core.contract+1]
impl UserDirs {
    #[allow(dead_code)]
    pub(crate) fn from_parts(
        home_dir: AbsolutePathBuf,
        data_dir: AbsolutePathBuf,
        cache_dir: AbsolutePathBuf,
    ) -> Self {
        Self {
            home_dir,
            data_dir,
            cache_dir,
        }
    }

    /// Resolves base user directories fresh from the operating system or environment.
    pub fn new() -> Result<Self, Error> {
        #[cfg(target_os = "android")]
        return crate::android::user::user_dirs();
        #[cfg(target_os = "ios")]
        return crate::ios::user::user_dirs();
        #[cfg(target_os = "macos")]
        return crate::macos::user::user_dirs();
        #[cfg(windows)]
        return crate::windows::user::user_dirs();
        #[cfg(all(
            unix,
            not(any(target_os = "android", target_os = "ios", target_os = "macos"))
        ))]
        return crate::linux::user::user_dirs();
    }

    /// Returns the user's home (or mobile container root) directory.
    pub fn home_dir(&self) -> &AbsolutePath {
        &self.home_dir
    }

    /// Returns the user's base data directory.
    pub fn data_dir(&self) -> &AbsolutePath {
        &self.data_dir
    }

    /// Returns the user's base cache directory.
    pub fn cache_dir(&self) -> &AbsolutePath {
        &self.cache_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [spec:pathos:def:core.contract+1/test]
    #[test]
    fn app_and_user_dirs_are_pure() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().to_path_buf().to_absolute_path_buf().unwrap();
        let data = base.join("data").to_absolute_path_buf().unwrap();
        let config = base.join("config").to_absolute_path_buf().unwrap();
        let cache = base.join("cache").to_absolute_path_buf().unwrap();
        let log = base.join("log").to_absolute_path_buf().unwrap();
        let temp = base.join("tmp").to_absolute_path_buf().unwrap();

        let app = AppDirs::from_parts(
            data.clone(),
            config.clone(),
            cache.clone(),
            log.clone(),
            temp.clone(),
        );
        assert_eq!(app, app.clone());
        assert_eq!(app.data_dir(), data.as_ref());
        assert_eq!(app.config_dir(), config.as_ref());
        assert_eq!(app.cache_dir(), cache.as_ref());
        assert_eq!(app.log_dir(), log.as_ref());
        assert_eq!(app.temporary_dir(), temp.as_ref());
        assert!(!data.exists());
        assert!(!temp.exists());
        assert!(app.data_iri().is_ok());
        assert!(app.config_iri().is_ok());
        assert!(app.cache_iri().is_ok());
        assert!(app.log_iri().is_ok());
        assert!(app.temporary_iri().is_ok());

        let user = UserDirs::from_parts(base.clone(), data.clone(), cache.clone());
        assert_eq!(user, user.clone());
        assert_eq!(user.home_dir(), base.as_ref());
        assert_eq!(user.data_dir(), data.as_ref());
        assert_eq!(user.cache_dir(), cache.as_ref());

        let err = Error::ContainerNotInitialized;
        assert_eq!(format!("{err}"), format!("{}", err.clone()));
    }

    // [spec:pathos:req:core.contract.platform-reexports+1/test]
    #[test]
    fn ensure_and_create_all_set_private_tmp() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().to_path_buf().to_absolute_path_buf().unwrap();
        let app = AppDirs::from_parts(
            base.join("data").to_absolute_path_buf().unwrap(),
            base.join("config").to_absolute_path_buf().unwrap(),
            base.join("cache").to_absolute_path_buf().unwrap(),
            base.join("log").to_absolute_path_buf().unwrap(),
            base.join("tmp").to_absolute_path_buf().unwrap(),
        );

        let cache = app.ensure_cache_dir().unwrap();
        assert!(cache.is_dir());
        assert!(!app.data_dir().exists());
        assert!(!app.temporary_dir().exists());

        app.create_all().unwrap();
        assert!(app.data_dir().is_dir());
        assert!(app.config_dir().is_dir());
        assert!(app.log_dir().is_dir());
        assert!(app.temporary_dir().is_dir());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(app.temporary_dir())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700);
        }

        let host_app = AppDirs::user("pathos-core-test").unwrap();
        assert!(host_app.data_dir().is_absolute());
        let host_sys = AppDirs::system("pathos-core-test").unwrap();
        assert!(host_sys.data_dir().is_absolute());
        let host_user = UserDirs::new().unwrap();
        assert!(host_user.home_dir().is_absolute());
    }
}
