use std::path::Path;

use objc2_foundation::{NSSearchPathDirectory, NSSearchPathDomainMask};

use crate::{AbsolutePath, AbsolutePathBuf, Error};

#[cfg(target_os = "macos")]
use crate::AbsolutePathBufExt;

use super::search_path;

// [spec:pathos:def:macos.dirs+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    home_dir: AbsolutePathBuf,
    data_dir: AbsolutePathBuf,
    cache_dir: AbsolutePathBuf,
    log_dir: AbsolutePathBuf,
    prefs_dir: AbsolutePathBuf,
    services_dir: AbsolutePathBuf,
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[cfg(target_os = "ios")]
pub fn home_dir() -> Result<AbsolutePathBuf, Error> {
    use crate::AbsolutePathBufExt;
    #[allow(deprecated)]
    std::env::home_dir()
        .and_then(|p| p.into_absolute_path_buf().ok())
        .ok_or(Error::NotFound("Home"))
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[cfg(target_os = "macos")]
pub fn home_dir() -> Result<AbsolutePathBuf, Error> {
    let fm = objc2_foundation::NSFileManager::defaultManager();
    let url = fm.homeDirectoryForCurrentUser();
    let ns_string = url.path().ok_or(Error::NotFound("Home"))?;
    Ok(std::path::PathBuf::from(ns_string.to_string()).into_absolute_path_buf()?)
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn application_support_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        None,
        "Application Support",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn data_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        None,
        "Application Support",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn preferences_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::LibraryDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        Some("Preferences"),
        "Preferences",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn cache_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::CachesDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        None,
        "Caches",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn log_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::LibraryDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        Some("Logs"),
        "Logs",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
#[inline]
pub fn services_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::LibraryDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        Some("Services"),
        "Services",
    )
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            home_dir: home_dir()?,
            data_dir: application_support_dir()?,
            cache_dir: cache_dir()?,
            log_dir: log_dir()?,
            prefs_dir: preferences_dir()?,
            services_dir: services_dir()?,
        })
    }

    pub fn home_dir(&self) -> &AbsolutePath {
        &self.home_dir
    }

    pub fn application_support_dir(&self) -> &AbsolutePath {
        &self.data_dir
    }

    pub fn data_dir(&self) -> &AbsolutePath {
        &self.data_dir
    }

    pub fn cache_dir(&self) -> &AbsolutePath {
        &self.cache_dir
    }

    pub fn log_dir(&self) -> &AbsolutePath {
        &self.log_dir
    }

    pub fn preferences_dir(&self) -> &AbsolutePath {
        &self.prefs_dir
    }

    pub fn services_dir(&self) -> &AbsolutePath {
        &self.services_dir
    }
}

pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir,
        d.data_dir,
        d.cache_dir,
    ))
}

// [spec:pathos:req:macos.dirs.user-app-dirs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let dirs = Dirs::new()?;
    let data_dir = dirs.application_support_dir().join_relative(prefix)?;
    let config_dir = data_dir.join_relative("config")?;
    let cache_dir = dirs.cache_dir().join_relative(prefix)?;
    let temporary_dir = cache_dir.join_relative("tmp")?;
    let log_dir = dirs.log_dir().join_relative(prefix)?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:macos.dirs+1]
// [spec:pathos:req:macos.dirs.user-app-dirs+1]
crate::define_app_dir_shorthands!();

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    // [spec:pathos:def:macos.dirs+1/test]
    // [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1/test]
    #[test]
    fn user_base_dirs_resolve_freshly() {
        let dirs = Dirs::new().unwrap();
        assert_eq!(dirs, dirs.clone());
        assert_eq!(dirs.home_dir(), home_dir().unwrap().as_ref());
        assert_eq!(
            dirs.application_support_dir(),
            application_support_dir().unwrap().as_ref()
        );
        assert_eq!(dirs.data_dir(), data_dir().unwrap().as_ref());
        assert_eq!(dirs.cache_dir(), cache_dir().unwrap().as_ref());
        assert_eq!(dirs.log_dir(), log_dir().unwrap().as_ref());
        assert_eq!(dirs.preferences_dir(), preferences_dir().unwrap().as_ref());
        assert_eq!(dirs.services_dir(), services_dir().unwrap().as_ref());
        assert!(
            dirs.application_support_dir()
                .ends_with("Library/Application Support")
        );
        assert!(dirs.cache_dir().ends_with("Library/Caches"));
        assert!(dirs.log_dir().ends_with("Library/Logs"));
        assert!(dirs.preferences_dir().ends_with("Library/Preferences"));
        assert!(dirs.services_dir().ends_with("Library/Services"));
    }

    // [spec:pathos:req:macos.dirs.user-app-dirs+1/test]
    #[test]
    fn user_app_dirs_are_pure_and_match_shorthands() {
        let prefix = "pathos-pure-nonexistent-test-app";
        let app = AppDirs::new(prefix).unwrap();
        assert_eq!(app, app.clone());
        assert!(!app.data_dir().exists());
        assert!(!app.config_dir().exists());
        assert!(!app.cache_dir().exists());
        assert!(!app.temporary_dir().exists());
        assert!(!app.log_dir().exists());

        assert_eq!(app.data_dir(), app_data_dir(prefix).unwrap().as_ref());
        assert_eq!(app.config_dir(), app_config_dir(prefix).unwrap().as_ref());
        assert_eq!(app.cache_dir(), app_cache_dir(prefix).unwrap().as_ref());
        assert_eq!(app.log_dir(), app_log_dir(prefix).unwrap().as_ref());
        assert_eq!(
            app.temporary_dir(),
            app_temporary_dir(prefix).unwrap().as_ref()
        );
        assert!(app.config_dir().ends_with("config"));
        assert!(app.temporary_dir().ends_with("tmp"));

        assert_eq!(app.data_iri().unwrap(), iri::app_data_dir(prefix).unwrap());
        assert_eq!(
            app.config_iri().unwrap(),
            iri::app_config_dir(prefix).unwrap()
        );
        assert_eq!(
            app.cache_iri().unwrap(),
            iri::app_cache_dir(prefix).unwrap()
        );
        assert_eq!(app.log_iri().unwrap(), iri::app_log_dir(prefix).unwrap());
        assert_eq!(
            app.temporary_iri().unwrap(),
            iri::app_temporary_dir(prefix).unwrap()
        );
    }
}
