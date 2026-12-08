use std::path::Path;

use windirs::FolderId;

use crate::{AbsolutePathBuf, Error};

use super::known_folder;

// [spec:pathos:req:windows.dirs.system-dirs+1]
#[inline]
fn program_data_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::ProgramData, "ProgramData")
}

// [spec:pathos:req:windows.dirs.system-dirs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let data_dir = program_data_dir()?.join_relative(prefix)?;
    let config_dir = data_dir.join_relative("config")?;
    let cache_dir = data_dir.join_relative("cache")?;
    let log_dir = data_dir.join_relative("log")?;
    let temporary_dir = cache_dir.join_relative("tmp")?;
    Ok(crate::AppDirs::from_parts(
        data_dir,
        config_dir,
        cache_dir,
        log_dir,
        temporary_dir,
    ))
}

// [spec:pathos:def:windows.dirs+1]
// [spec:pathos:req:windows.dirs.system-dirs+1]
crate::define_app_dir_shorthands!();

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    // [spec:pathos:req:windows.dirs.system-dirs+1/test]
    #[test]
    fn basic_app() {
        let prefix = "Special Company/Bad App";
        let app = AppDirs::new(prefix).unwrap();
        assert_eq!(app, app.clone());
        assert_eq!(
            app_temporary_dir(prefix).unwrap().to_path(),
            Path::new(r"C:\ProgramData\Special Company\Bad App\cache\tmp")
        );
        assert_eq!(app.data_dir(), app_data_dir(prefix).unwrap().as_ref());
        assert_eq!(app.config_dir(), app_config_dir(prefix).unwrap().as_ref());
        assert_eq!(app.cache_dir(), app_cache_dir(prefix).unwrap().as_ref());
        assert_eq!(app.log_dir(), app_log_dir(prefix).unwrap().as_ref());
        assert_eq!(
            app.temporary_dir(),
            app_temporary_dir(prefix).unwrap().as_ref()
        );
        assert!(iri::app_data_dir(prefix).is_ok());
        assert!(iri::app_config_dir(prefix).is_ok());
        assert!(iri::app_cache_dir(prefix).is_ok());
        assert!(iri::app_log_dir(prefix).is_ok());
        assert!(iri::app_temporary_dir(prefix).is_ok());
    }
}
