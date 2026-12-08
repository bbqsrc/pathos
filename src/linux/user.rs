use std::path::Path;

use crate::{AbsolutePath, AbsolutePathBuf, Error, xdg};

// [spec:pathos:req:linux.dirs.user-xdg+1]
pub use crate::xdg::{cache_home as cache_dir, data_home as data_dir, home_dir};

// [spec:pathos:def:linux.dirs+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    home_dir: AbsolutePathBuf,
    data_dir: AbsolutePathBuf,
    cache_dir: AbsolutePathBuf,
}

// [spec:pathos:req:linux.dirs.user-xdg+1]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            home_dir: xdg::home_dir()?,
            data_dir: xdg::data_home()?,
            cache_dir: xdg::cache_home()?,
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

#[allow(dead_code)]
pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir,
        d.data_dir,
        d.cache_dir,
    ))
}

// [spec:pathos:req:linux.dirs.user-xdg+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let data_dir = xdg::data_home()?.join_relative(prefix)?;
    let config_dir = xdg::config_home()?.join_relative(prefix)?;
    let cache_dir = xdg::cache_home()?.join_relative(prefix)?;
    let temporary_dir = cache_dir.join_relative("tmp")?;
    let log_dir = data_dir.join_relative("log")?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:linux.dirs+1]
// [spec:pathos:req:linux.dirs.user-xdg+1]
crate::define_app_dir_shorthands!();

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    // [spec:pathos:def:linux.dirs+1/test]
    // [spec:pathos:req:linux.dirs.user-xdg+1/test]
    #[test]
    fn linux_user_dirs_are_pure_and_match_xdg() {
        let _guard = crate::xdg::tests::ENV_LOCK.lock().unwrap();
        let dirs = Dirs::new().unwrap();
        assert_eq!(dirs, dirs.clone());
        assert_eq!(dirs.home_dir(), home_dir().unwrap().as_ref());
        assert_eq!(dirs.data_dir(), data_dir().unwrap().as_ref());
        assert_eq!(dirs.cache_dir(), cache_dir().unwrap().as_ref());

        let prefix = "pathos-linux-pure-test";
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
        assert!(app.log_dir().ends_with("log"));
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
