use std::ffi::{CStr, OsStr};
use std::os::{raw::c_char, unix::ffi::OsStrExt};
use std::path::Path;
use std::sync::OnceLock;

use crate::{AbsolutePath, AbsolutePathBuf, AbsolutePathExt, Error};

// [spec:pathos:def:android.container+1]
// [spec:pathos:sem:android.container.init-ffi+1]
pub(crate) static CONTAINER_PATH: OnceLock<AbsolutePathBuf> = OnceLock::new();

// [spec:pathos:def:android.container+1]
// [spec:pathos:req:android.container.user-dirs+1]
#[inline]
pub fn container_path() -> Result<AbsolutePathBuf, Error> {
    CONTAINER_PATH
        .get()
        .cloned()
        .ok_or(Error::ContainerNotInitialized)
}

// [spec:pathos:sem:android.container.init-ffi+1]
pub fn set_container_path<P: AsRef<Path>>(path: P) -> Result<bool, Error> {
    let abs = path.as_ref().to_absolute_path_buf()?;
    if CONTAINER_PATH.set(abs.clone()).is_ok() {
        log::info!("Container path set to: '{}'", abs);
        Ok(true)
    } else {
        log::warn!("Container path already initialized; ignoring '{}'", abs);
        Ok(false)
    }
}

/// Initializes the Android container path from a NUL-terminated C string.
///
/// Returns `0` when newly set, `1` when already initialized, or `-1` on null or invalid path.
///
/// # Safety
///
/// `container_path` must be either null or a valid pointer to a NUL-terminated C string.
// [spec:pathos:sem:android.container.init-ffi+1]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pathos_set_container_path(container_path: *const c_char) -> i32 {
    if container_path.is_null() {
        log::error!("Invalid `container_path` passed; no Android container set.");
        return -1;
    }

    let c_str = unsafe { CStr::from_ptr(container_path) };
    let os_str = OsStr::from_bytes(c_str.to_bytes());
    let path: &Path = os_str.as_ref();

    match set_container_path(path) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(err) => {
            log::error!(
                "Invalid Android container path '{}': {}",
                path.display(),
                err
            );
            -1
        }
    }
}

// [spec:pathos:def:android.container+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    home_dir: AbsolutePathBuf,
    data_dir: AbsolutePathBuf,
    cache_dir: AbsolutePathBuf,
}

// [spec:pathos:req:android.container.user-dirs+1]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        let base = container_path()?;
        let data_dir = base.join_relative("files/data")?;
        let cache_dir = base.join_relative("cache")?;
        Ok(Self {
            home_dir: base,
            data_dir,
            cache_dir,
        })
    }

    pub fn home_dir(&self) -> &AbsolutePath {
        &self.home_dir
    }

    pub fn data_dir(&self) -> &AbsolutePath {
        &self.data_dir
    }

    pub fn cache_dir(&self) -> &AbsolutePath {
        &self.cache_dir
    }
}

// [spec:pathos:req:android.container.user-dirs+1]
#[inline]
pub fn home_dir() -> Result<AbsolutePathBuf, Error> {
    Ok(Dirs::new()?.home_dir)
}

// [spec:pathos:req:android.container.user-dirs+1]
#[inline]
pub fn data_dir() -> Result<AbsolutePathBuf, Error> {
    Ok(Dirs::new()?.data_dir)
}

// [spec:pathos:req:android.container.user-dirs+1]
#[inline]
pub fn cache_dir() -> Result<AbsolutePathBuf, Error> {
    Ok(Dirs::new()?.cache_dir)
}

#[allow(dead_code)]
pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir,
        d.data_dir,
        d.cache_dir,
    ))
}

// [spec:pathos:req:android.container.user-dirs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let base = container_path()?;
    let data_dir = base.join_relative("files/data")?.join_relative(prefix)?;
    let config_dir = base.join_relative("files/config")?.join_relative(prefix)?;
    let log_dir = base.join_relative("files/log")?.join_relative(prefix)?;
    let cache_dir = base.join_relative("cache")?.join_relative(prefix)?;
    let temporary_dir = cache_dir.join_relative("tmp")?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:android.container+1]
// [spec:pathos:req:android.container.user-dirs+1]
crate::define_app_dir_shorthands!(without_iri);

// [spec:pathos:def:android.container+1]
pub mod iri {
    use std::path::Path;

    use iref::IriBuf;

    use crate::Error;
    use crate::path::absolute::build_container_iri;

    // [spec:pathos:req:android.container.user-dirs+1]
    #[inline]
    pub fn app_data_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["files", "data"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:android.container.user-dirs+1]
    #[inline]
    pub fn app_config_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["files", "config"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:android.container.user-dirs+1]
    #[inline]
    pub fn app_log_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["files", "log"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:android.container.user-dirs+1]
    #[inline]
    pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["cache"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:android.container.user-dirs+1]
    #[inline]
    pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["cache"], prefix.as_ref(), &["tmp"])
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;

    // [spec:pathos:def:android.container+1/test]
    // [spec:pathos:sem:android.container.init-ffi+1/test]
    // [spec:pathos:req:android.container.user-dirs+1/test]
    #[test]
    fn container_ffi_lifecycle_and_sandbox_layout() {
        let space_prefix = "Special Company/Bad App";
        assert_eq!(
            iri::app_data_dir(space_prefix).unwrap().as_str(),
            "container:/files/data/Special%20Company/Bad%20App/"
        );
        assert_eq!(
            iri::app_config_dir(space_prefix).unwrap().as_str(),
            "container:/files/config/Special%20Company/Bad%20App/"
        );
        assert_eq!(
            iri::app_log_dir(space_prefix).unwrap().as_str(),
            "container:/files/log/Special%20Company/Bad%20App/"
        );
        assert_eq!(
            iri::app_cache_dir(space_prefix).unwrap().as_str(),
            "container:/cache/Special%20Company/Bad%20App/"
        );
        assert_eq!(
            iri::app_temporary_dir(space_prefix).unwrap().as_str(),
            "container:/cache/Special%20Company/Bad%20App/tmp/"
        );
        assert!(matches!(
            iri::app_cache_dir("../escape"),
            Err(Error::PathNotAbsolute(_))
        ));
        assert!(matches!(
            iri::app_cache_dir("/etc/passwd"),
            Err(Error::PathNotAbsolute(_))
        ));

        assert!(matches!(
            container_path(),
            Err(Error::ContainerNotInitialized)
        ));
        assert!(matches!(Dirs::new(), Err(Error::ContainerNotInitialized)));
        assert!(matches!(
            AppDirs::new("demo"),
            Err(Error::ContainerNotInitialized)
        ));

        assert_eq!(unsafe { pathos_set_container_path(std::ptr::null()) }, -1);
        let rel = CString::new("relative/dir").unwrap();
        assert_eq!(unsafe { pathos_set_container_path(rel.as_ptr()) }, -1);
        assert!(matches!(
            set_container_path("relative/dir"),
            Err(Error::PathNotAbsolute(_))
        ));

        let valid = CString::new("/data/user/0/org.example.app").unwrap();
        assert_eq!(unsafe { pathos_set_container_path(valid.as_ptr()) }, 0);
        assert_eq!(unsafe { pathos_set_container_path(valid.as_ptr()) }, 1);
        assert!(!set_container_path("/data/user/0/other").unwrap());

        assert_eq!(
            container_path().unwrap().to_path(),
            Path::new("/data/user/0/org.example.app")
        );

        let dirs = Dirs::new().unwrap();
        assert_eq!(dirs, dirs.clone());
        assert_eq!(dirs.home_dir(), home_dir().unwrap().as_ref());
        assert_eq!(
            dirs.data_dir().to_path(),
            Path::new("/data/user/0/org.example.app/files/data")
        );
        assert_eq!(
            dirs.cache_dir().to_path(),
            Path::new("/data/user/0/org.example.app/cache")
        );

        let app = AppDirs::new("my-app").unwrap();
        assert_eq!(app, app.clone());
        assert_eq!(
            app.data_dir().to_path(),
            Path::new("/data/user/0/org.example.app/files/data/my-app")
        );
        assert_eq!(
            app.config_dir().to_path(),
            Path::new("/data/user/0/org.example.app/files/config/my-app")
        );
        assert_eq!(
            app.log_dir().to_path(),
            Path::new("/data/user/0/org.example.app/files/log/my-app")
        );
        assert_eq!(
            app.cache_dir().to_path(),
            Path::new("/data/user/0/org.example.app/cache/my-app")
        );
        assert_eq!(
            app.temporary_dir().to_path(),
            Path::new("/data/user/0/org.example.app/cache/my-app/tmp")
        );
        assert_eq!(app.data_dir(), app_data_dir("my-app").unwrap().as_ref());
        assert_eq!(app.config_dir(), app_config_dir("my-app").unwrap().as_ref());
        assert_eq!(app.cache_dir(), app_cache_dir("my-app").unwrap().as_ref());
        assert_eq!(app.log_dir(), app_log_dir("my-app").unwrap().as_ref());
        assert_eq!(
            app.temporary_dir(),
            app_temporary_dir("my-app").unwrap().as_ref()
        );
    }
}
