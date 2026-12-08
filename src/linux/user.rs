use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::{AbsolutePathBufExt, Error, xdg, xdg::home_dir};

// [spec:pathos:req:linux.dirs.user-xdg]
static DIRS: LazyLock<Result<Dirs, Error>> = LazyLock::new(Dirs::new);

// [spec:pathos:def:linux.dirs]
pub struct Dirs {
    home_dir: PathBuf,
    data_dir: PathBuf,
    cache_dir: PathBuf,
}

// [spec:pathos:req:linux.dirs.user-xdg]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            home_dir: home_dir()?.into_path_buf(),
            data_dir: xdg::data_home()?.into_path_buf(),
            cache_dir: xdg::cache_home()?.into_path_buf(),
        })
    }

    pub fn home_dir(&self) -> &Path {
        &self.home_dir
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}

#[allow(dead_code)]
pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir().to_path_buf().to_absolute_path_buf()?,
        d.data_dir().to_path_buf().to_absolute_path_buf()?,
        d.cache_dir().to_path_buf().to_absolute_path_buf()?,
    ))
}

#[allow(dead_code)]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = prefix.as_ref();
    let data_dir = xdg::data_home()?.join(prefix);
    let config_dir = xdg::config_home()?.join(prefix);
    let cache_dir = xdg::cache_home()?.join(prefix);
    Ok(crate::AppDirs::from_parts(
        data_dir.clone().to_absolute_path_buf()?,
        config_dir.to_absolute_path_buf()?,
        cache_dir.clone().to_absolute_path_buf()?,
        data_dir.join("log").to_absolute_path_buf()?,
        cache_dir.join("tmp").to_absolute_path_buf()?,
    ))
}

// [spec:pathos:def:linux.dirs]
pub struct AppDirs {
    data_dir: PathBuf,
    config_dir: PathBuf,
    cache_dir: PathBuf,
    log_dir: PathBuf,
    temporary_dir: PathBuf,
}

// [spec:pathos:req:linux.dirs.user-xdg]
impl AppDirs {
    pub fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>,
    {
        let prefix = prefix.into();

        let data_dir = xdg::data_home()?.join(&prefix);
        let config_dir = xdg::config_home()?.join(&prefix);
        let cache_dir = xdg::cache_home()?.join(&prefix);
        let temporary_dir = cache_dir.join("tmp");
        let log_dir = data_dir.join("log");

        let user_dirs = Self {
            config_dir,
            temporary_dir,
            log_dir,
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

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn data_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.data_dir())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn cache_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.cache_dir())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn app_data_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.data_dir().to_path_buf())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn app_config_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.config_dir().to_path_buf())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn app_log_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.log_dir().to_path_buf())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.cache_dir().to_path_buf())
}

// [spec:pathos:req:linux.dirs.user-xdg]
#[inline]
pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.temporary_dir().to_path_buf())
}

// [spec:pathos:def:linux.dirs]
pub mod iri {
    use crate::{Error, path::absolute::AbsolutePathBufExt};
    use iref::IriBuf;
    use std::path::PathBuf;

    // [spec:pathos:req:linux.dirs.user-xdg]
    #[inline]
    pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_cache_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }

    // [spec:pathos:req:linux.dirs.user-xdg]
    #[inline]
    pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_temporary_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }
}
