use std::path::Path;

use objc2_foundation::{NSSearchPathDirectory, NSSearchPathDomainMask};

use crate::{AbsolutePathBuf, Error};

use super::search_path;

// [spec:pathos:req:macos.dirs.system-dirs+1]
#[inline]
pub fn services_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::LibraryDirectory,
        NSSearchPathDomainMask::LocalDomainMask,
        Some("Services"),
        "Services",
    )
}

// [spec:pathos:req:macos.dirs.system-dirs+1]
#[inline]
pub fn application_support_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::LocalDomainMask,
        None,
        "Application Support",
    )
}

// [spec:pathos:req:macos.dirs.system-dirs+1]
#[inline]
pub fn data_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::LocalDomainMask,
        None,
        "Application Support",
    )
}

// [spec:pathos:req:macos.dirs.system-dirs+1]
#[inline]
pub fn cache_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::CachesDirectory,
        NSSearchPathDomainMask::LocalDomainMask,
        None,
        "Caches",
    )
}

// [spec:pathos:req:macos.dirs.system-dirs+1]
#[inline]
pub fn log_dir() -> Result<AbsolutePathBuf, Error> {
    search_path(
        NSSearchPathDirectory::LibraryDirectory,
        NSSearchPathDomainMask::LocalDomainMask,
        Some("Logs"),
        "Logs",
    )
}

// [spec:pathos:req:macos.dirs.system-dirs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let data_dir = application_support_dir()?.join_relative(prefix)?;
    let config_dir = data_dir.join_relative("config")?;
    let cache_dir = cache_dir()?.join_relative(prefix)?;
    let temporary_dir = cache_dir.join_relative("tmp")?;
    let log_dir = log_dir()?.join_relative(prefix)?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:macos.dirs+1]
// [spec:pathos:req:macos.dirs.system-dirs+1]
crate::define_app_dir_shorthands!();

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    // [spec:pathos:req:macos.dirs.system-dirs+1/test]
    #[test]
    fn system_dirs_are_pure_and_unified() {
        let prefix = "pathos-system-test-app";
        assert_eq!(
            services_dir().unwrap().to_path(),
            Path::new("/Library/Services")
        );
        assert_eq!(
            application_support_dir().unwrap().to_path(),
            Path::new("/Library/Application Support")
        );
        assert_eq!(data_dir().unwrap(), application_support_dir().unwrap());
        assert_eq!(cache_dir().unwrap().to_path(), Path::new("/Library/Caches"));
        assert_eq!(log_dir().unwrap().to_path(), Path::new("/Library/Logs"));

        let app = AppDirs::new(prefix).unwrap();
        assert_eq!(app, app.clone());
        assert_eq!(app.data_dir(), app_data_dir(prefix).unwrap().as_ref());
        assert_eq!(app.config_dir(), app_config_dir(prefix).unwrap().as_ref());
        assert!(app.config_dir().ends_with("config"));
        assert_eq!(app.cache_dir(), app_cache_dir(prefix).unwrap().as_ref());
        assert_eq!(
            app.temporary_dir(),
            app_temporary_dir(prefix).unwrap().as_ref()
        );
        assert_eq!(app.log_dir(), app_log_dir(prefix).unwrap().as_ref());
        assert!(!app.data_dir().exists());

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
