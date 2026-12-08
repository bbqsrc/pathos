use std::path::{Path, PathBuf};

use crate::{AbsolutePathBufExt, Error};

// [spec:pathos:req:linux.dirs.system-fhs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let data_dir = PathBuf::from("/usr/share")
        .into_absolute_path_buf()?
        .join_relative(prefix)?;
    let config_dir = PathBuf::from("/etc")
        .into_absolute_path_buf()?
        .join_relative(prefix)?;
    let cache_dir = PathBuf::from("/var/cache")
        .into_absolute_path_buf()?
        .join_relative(prefix)?;
    let temporary_dir = PathBuf::from("/var/tmp")
        .into_absolute_path_buf()?
        .join_relative(prefix)?;
    let log_dir = PathBuf::from("/var/log")
        .into_absolute_path_buf()?
        .join_relative(prefix)?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:linux.dirs+1]
// [spec:pathos:req:linux.dirs.system-fhs+1]
crate::define_app_dir_shorthands!();

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    // [spec:pathos:req:linux.dirs.system-fhs+1/test]
    #[test]
    fn linux_system_dirs_match_fhs_and_are_pure() {
        let prefix = "pathos-fhs-test";
        let app = AppDirs::new(prefix).unwrap();
        assert_eq!(app, app.clone());
        assert_eq!(
            app.data_dir().to_path(),
            Path::new("/usr/share/pathos-fhs-test")
        );
        assert_eq!(
            app.config_dir().to_path(),
            Path::new("/etc/pathos-fhs-test")
        );
        assert_eq!(
            app.cache_dir().to_path(),
            Path::new("/var/cache/pathos-fhs-test")
        );
        assert_eq!(
            app.temporary_dir().to_path(),
            Path::new("/var/tmp/pathos-fhs-test")
        );
        assert_eq!(
            app.log_dir().to_path(),
            Path::new("/var/log/pathos-fhs-test")
        );
        assert!(!app.data_dir().exists());

        assert_eq!(app.data_dir(), app_data_dir(prefix).unwrap().as_ref());
        assert_eq!(app.config_dir(), app_config_dir(prefix).unwrap().as_ref());
        assert_eq!(app.cache_dir(), app_cache_dir(prefix).unwrap().as_ref());
        assert_eq!(
            app.temporary_dir(),
            app_temporary_dir(prefix).unwrap().as_ref()
        );
        assert_eq!(app.log_dir(), app_log_dir(prefix).unwrap().as_ref());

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
