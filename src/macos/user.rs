use objc2_foundation::{NSSearchPathDirectory, NSSearchPathDomainMask};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::{AbsolutePathBufExt, Error};

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
static DIRS: LazyLock<Result<Dirs, Error>> = LazyLock::new(Dirs::new);

// [spec:pathos:def:macos.dirs]
pub struct Dirs {
    home_dir: PathBuf,
    data_dir: &'static PathBuf,
    cache_dir: &'static PathBuf,
    log_dir: &'static PathBuf,
    prefs_dir: &'static PathBuf,
    services_dir: &'static PathBuf,
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
impl Dirs {
    fn application_support_dir(&self) -> &Path {
        self.data_dir
    }

    fn log_dir(&self) -> &Path {
        self.log_dir
    }

    fn preferences_dir(&self) -> &Path {
        self.prefs_dir
    }

    fn services_dir(&self) -> &Path {
        self.services_dir
    }
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[cfg(target_os = "ios")]
fn _home_dir() -> PathBuf {
    #[allow(deprecated)]
    std::env::home_dir()
        .expect("no container found for current app when attempting to get home dir")
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[cfg(target_os = "macos")]
fn _home_dir() -> PathBuf {
    let fm = objc2_foundation::NSFileManager::defaultManager();
    let url = fm.homeDirectoryForCurrentUser();
    PathBuf::from(url.path().expect("home directory URL has path").to_string())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        let home_dir = _home_dir();

        let dirs = (|| -> Result<Dirs, &Error> {
            Ok(Self {
                data_dir: static_path!(
                    NSSearchPathDirectory::ApplicationSupportDirectory,
                    NSSearchPathDomainMask::UserDomainMask
                )
                .as_ref()?,
                cache_dir: static_path!(
                    NSSearchPathDirectory::CachesDirectory,
                    NSSearchPathDomainMask::UserDomainMask
                )
                .as_ref()?,
                log_dir: static_path!(
                    NSSearchPathDirectory::LibraryDirectory,
                    NSSearchPathDomainMask::UserDomainMask,
                    "Logs"
                )
                .as_ref()?,
                prefs_dir: static_path!(
                    NSSearchPathDirectory::LibraryDirectory,
                    NSSearchPathDomainMask::UserDomainMask,
                    "Preferences"
                )
                .as_ref()?,
                services_dir: static_path!(
                    NSSearchPathDirectory::LibraryDirectory,
                    NSSearchPathDomainMask::UserDomainMask,
                    "Services"
                )
                .as_ref()?,
                home_dir,
            })
        })()
        .map_err(|e| e.clone())?;

        Ok(dirs)
    }

    pub fn home_dir(&self) -> &Path {
        &self.home_dir
    }

    pub fn data_dir(&self) -> &Path {
        self.data_dir
    }

    pub fn cache_dir(&self) -> &Path {
        self.cache_dir
    }
}

pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir().to_path_buf().to_absolute_path_buf()?,
        d.data_dir().to_path_buf().to_absolute_path_buf()?,
        d.cache_dir().to_path_buf().to_absolute_path_buf()?,
    ))
}

pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = prefix.as_ref();
    let dirs = Dirs::new()?;
    let data_dir = dirs.application_support_dir().join(prefix);
    let cache_dir = dirs.cache_dir().join(prefix);
    Ok(crate::AppDirs::from_parts(
        data_dir.clone().to_absolute_path_buf()?,
        data_dir.join("config").to_absolute_path_buf()?,
        cache_dir.clone().to_absolute_path_buf()?,
        dirs.log_dir().join(prefix).to_absolute_path_buf()?,
        cache_dir.join("tmp").to_absolute_path_buf()?,
    ))
}

// [spec:pathos:def:macos.dirs]
pub struct AppDirs {
    data_dir: PathBuf,
    config_dir: PathBuf,
    cache_dir: PathBuf,
    log_dir: PathBuf,
    temporary_dir: PathBuf,
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
impl AppDirs {
    pub fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>,
    {
        let prefix = prefix.into();
        let dirs = Dirs::new()?;

        let data_dir = dirs.application_support_dir().join(&prefix);
        let cache_dir = dirs.cache_dir().join(&prefix);

        let user_dirs = Self {
            config_dir: data_dir.join("config"),
            temporary_dir: cache_dir.join("tmp"),
            log_dir: dirs.log_dir().join(&prefix),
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

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn home_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.home_dir())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn application_support_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.application_support_dir())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn data_dir() -> Result<&'static Path, Error> {
    application_support_dir()
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn preferences_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.preferences_dir())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn cache_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.cache_dir())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn log_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.log_dir())
}

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
#[inline]
pub fn services_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.services_dir())
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
#[inline]
pub fn app_data_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.data_dir().to_path_buf())
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
#[inline]
pub fn app_config_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.config_dir().to_path_buf())
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
#[inline]
pub fn app_log_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.log_dir().to_path_buf())
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
#[inline]
pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.cache_dir().to_path_buf())
}

// [spec:pathos:req:macos.dirs.user-app-dirs]
#[inline]
pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.temporary_dir().to_path_buf())
}

// [spec:pathos:def:macos.dirs]
pub mod iri {
    use crate::Error;
    use crate::path::absolute::AbsolutePathBufExt;
    use iref::IriBuf;
    use std::path::PathBuf;

    // [spec:pathos:req:macos.dirs.user-app-dirs]
    #[inline]
    pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_cache_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }

    // [spec:pathos:req:macos.dirs.user-app-dirs]
    #[inline]
    pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_temporary_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }
}
