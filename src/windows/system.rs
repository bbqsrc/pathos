use crate::{AbsolutePathBufExt, Error};
use std::path::{Path, PathBuf};

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
fn config_dir() -> Result<&'static Path, Error> {
    windows_path!(windirs::FolderId::ProgramData)
        .as_deref()
        .ok_or(Error::NotFound("ProgramData"))
}

// [spec:pathos:def:windows.dirs]
pub struct AppDirs {
    data_dir: PathBuf,
    config_dir: PathBuf,
    cache_dir: PathBuf,
    log_dir: PathBuf,
    temporary_dir: PathBuf,
}

pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = prefix.as_ref();
    let base = config_dir()?;
    let data_dir = base.join(prefix);
    let cache_dir = data_dir.join("cache");
    Ok(crate::AppDirs::from_parts(
        data_dir.clone().to_absolute_path_buf()?,
        data_dir.join("config").to_absolute_path_buf()?,
        cache_dir.clone().to_absolute_path_buf()?,
        data_dir.join("log").to_absolute_path_buf()?,
        cache_dir.join("tmp").to_absolute_path_buf()?,
    ))
}

// [spec:pathos:req:windows.dirs.system-dirs]
impl AppDirs {
    pub fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>,
    {
        let prefix = prefix.into();

        let config_dir = config_dir()?;

        let data_dir = config_dir.join(&prefix);
        let cache_dir = data_dir.join("cache");

        let user_dirs = Self {
            config_dir: data_dir.join("config"),
            log_dir: data_dir.join("log"),
            temporary_dir: cache_dir.join("tmp"),
            data_dir,
            cache_dir,
        };

        user_dirs.create()?;

        Ok(user_dirs)
    }

    pub fn create(&self) -> Result<(), Error> {
        crate::create_all_paths([
            self.data_dir(),
            self.config_dir(),
            self.cache_dir(),
            self.temporary_dir(),
            self.log_dir(),
        ])
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn log_dir(&self) -> &Path {
        &self.log_dir
    }

    pub fn temporary_dir(&self) -> &Path {
        &self.temporary_dir
    }
}

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
pub fn app_data_dir<P: AsRef<Path>>(prefix: P) -> Result<PathBuf, Error> {
    config_dir().map(|x| x.join(prefix))
}

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
pub fn app_config_dir<P: AsRef<Path>>(prefix: P) -> Result<PathBuf, Error> {
    app_data_dir(prefix).map(|x| x.join("config"))
}

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> Result<PathBuf, Error> {
    app_data_dir(prefix).map(|x| x.join("cache"))
}

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
pub fn app_log_dir<P: AsRef<Path>>(prefix: P) -> Result<PathBuf, Error> {
    app_data_dir(prefix).map(|x| x.join("log"))
}

// [spec:pathos:req:windows.dirs.system-dirs]
#[inline]
pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> Result<PathBuf, Error> {
    app_cache_dir(prefix).map(|x| x.join("tmp"))
}

// [spec:pathos:def:windows.dirs]
pub mod iri {
    use crate::Error;
    use crate::path::absolute::AbsolutePathBufExt;
    use iref::IriBuf;
    use std::path::Path;

    // [spec:pathos:req:windows.dirs.system-dirs]
    #[inline]
    pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_temporary_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }

    // [spec:pathos:req:windows.dirs.system-dirs]
    #[inline]
    pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_cache_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    // [spec:pathos:req:windows.dirs.system-dirs/test]
    #[test]
    fn basic_app() {
        assert_eq!(
            app_temporary_dir("Special Company/Bad App").unwrap(),
            Path::new(r"C:\ProgramData\Special Company\Bad App\cache\tmp\")
        )
    }

    #[test]
    fn system_app_dirs_matches_free_functions() {
        let dirs = app_dirs("Special Company/Bad App").unwrap();
        assert_eq!(
            dirs.data_dir().to_path(),
            app_data_dir("Special Company/Bad App").unwrap()
        );
        assert_eq!(
            dirs.config_dir().to_path(),
            app_config_dir("Special Company/Bad App").unwrap()
        );
        assert_eq!(
            dirs.cache_dir().to_path(),
            app_cache_dir("Special Company/Bad App").unwrap()
        );
        assert_eq!(
            dirs.log_dir().to_path(),
            app_log_dir("Special Company/Bad App").unwrap()
        );
        assert_eq!(
            dirs.temporary_dir().to_path(),
            app_temporary_dir("Special Company/Bad App").unwrap()
        );
    }
}
