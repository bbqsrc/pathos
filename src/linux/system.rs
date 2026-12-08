use std::path::{Path, PathBuf};

use crate::{AbsolutePathBufExt, Error};

// [spec:pathos:def:linux.dirs]
pub struct AppDirs {
    data_dir: PathBuf,
    config_dir: PathBuf,
    cache_dir: PathBuf,
    log_dir: PathBuf,
    temporary_dir: PathBuf,
}

#[allow(dead_code)]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = prefix.as_ref();
    Ok(crate::AppDirs::from_parts(
        app_data_dir(prefix).to_absolute_path_buf()?,
        app_config_dir(prefix).to_absolute_path_buf()?,
        app_cache_dir(prefix).to_absolute_path_buf()?,
        app_log_dir(prefix).to_absolute_path_buf()?,
        app_temporary_dir(prefix).to_absolute_path_buf()?,
    ))
}

// [spec:pathos:req:linux.dirs.system-fhs]
impl AppDirs {
    pub fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>,
    {
        let prefix = prefix.into();

        let data_dir = app_data_dir(&prefix);
        let cache_dir = app_cache_dir(&prefix);

        let user_dirs = Self {
            config_dir: data_dir.join("config"),
            temporary_dir: cache_dir.join("tmp"),
            log_dir: app_log_dir(&prefix),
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

// [spec:pathos:req:linux.dirs.system-fhs]
#[inline]
pub fn app_data_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    PathBuf::from("/usr/share/").join(prefix)
}

// [spec:pathos:req:linux.dirs.system-fhs]
#[inline]
pub fn app_config_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    PathBuf::from("/etc/").join(prefix)
}

// [spec:pathos:req:linux.dirs.system-fhs]
#[inline]
pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    PathBuf::from("/var/cache/").join(prefix)
}

// [spec:pathos:req:linux.dirs.system-fhs]
#[inline]
pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    PathBuf::from("/var/tmp/").join(prefix)
}

// [spec:pathos:req:linux.dirs.system-fhs]
#[inline]
pub fn app_log_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    PathBuf::from("/var/log/").join(prefix)
}
