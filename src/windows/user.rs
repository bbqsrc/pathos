use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::{AbsolutePathBufExt, Error};

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
static DIRS: LazyLock<Result<Dirs, Error>> = LazyLock::new(Dirs::new);

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub(crate) fn home_dir() -> Result<&'static Path, Error> {
    windows_path!(windirs::FolderId::Profile)
        .as_deref()
        .ok_or(Error::NotFound("Home"))
}

// [spec:pathos:def:windows.dirs]
pub struct Dirs {
    home_dir: &'static Path,
    roaming_dir: PathBuf,
    local_dir: PathBuf,
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        let home_dir = home_dir()?;
        let appdata_dir = home_dir.join("AppData");
        let roaming_dir = appdata_dir.join("Roaming");
        let local_dir = appdata_dir.join("Local");

        Ok(Self {
            local_dir,
            roaming_dir,
            home_dir,
        })
    }

    pub fn home_dir(&self) -> &Path {
        self.home_dir
    }

    pub fn data_dir(&self) -> &Path {
        &self.roaming_dir
    }

    pub fn cache_dir(&self) -> &Path {
        &self.local_dir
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
    let data_dir = dirs.data_dir().join(prefix);
    let cache_dir = dirs.cache_dir().join(prefix).join("cache");
    Ok(crate::AppDirs::from_parts(
        data_dir.clone().to_absolute_path_buf()?,
        data_dir.join("config").to_absolute_path_buf()?,
        cache_dir.clone().to_absolute_path_buf()?,
        data_dir.join("log").to_absolute_path_buf()?,
        cache_dir.join("tmp").to_absolute_path_buf()?,
    ))
}

// [spec:pathos:def:windows.dirs]
pub struct AppDirs {
    data_dir: PathBuf,
    config_dir: PathBuf,
    cache_dir: PathBuf,
    log_dir: PathBuf,
    temporary_dir: PathBuf,
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
impl AppDirs {
    pub fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>,
    {
        let prefix = prefix.into();
        let dirs = Dirs::new()?;

        let data_dir = dirs.data_dir().join(&prefix);
        let cache_dir = dirs.cache_dir().join(&prefix).join("cache");

        let user_dirs = Self {
            config_dir: data_dir.join("config"),
            temporary_dir: cache_dir.join("tmp"),
            log_dir: data_dir.join("log"),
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

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub fn roaming_dir() -> Result<&'static Path, Error> {
    data_dir()
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub fn local_dir() -> Result<&'static Path, Error> {
    cache_dir()
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub fn data_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.data_dir())
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub fn cache_dir() -> Result<&'static Path, Error> {
    dir!(|x| x.cache_dir())
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
#[inline]
pub fn app_data_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.data_dir().to_path_buf())
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
#[inline]
pub fn app_config_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.config_dir().to_path_buf())
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
#[inline]
pub fn app_log_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.log_dir().to_path_buf())
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
#[inline]
pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.cache_dir().to_path_buf())
}

// [spec:pathos:req:windows.dirs.user-app-dirs]
#[inline]
pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<PathBuf, Error> {
    AppDirs::new(prefix).map(|x| x.temporary_dir().to_path_buf())
}

// [spec:pathos:def:windows.dirs]
pub mod iri {
    use crate::Error;
    use crate::path::absolute::AbsolutePathBufExt;
    use iref::IriBuf;
    use std::path::PathBuf;

    // [spec:pathos:req:windows.dirs.user-app-dirs]
    #[inline]
    pub fn app_cache_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_cache_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }

    // [spec:pathos:req:windows.dirs.user-app-dirs]
    #[inline]
    pub fn app_temporary_dir<P: Into<PathBuf>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_temporary_dir(prefix)?
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }
}

#[cfg(all(windows, test))]
mod tests {
    use super::*;
    use crate::iri::IriBufExt;
    use crate::path::absolute::AbsolutePathBufExt;

    // [spec:pathos:req:windows.dirs.user-app-dirs/test]
    #[test]
    fn basic_app() {
        let expected = home_dir().unwrap();

        assert_eq!(
            app_temporary_dir("Special Company/Bad App").unwrap(),
            expected.join("AppData/Local/Special Company/Bad App/cache/tmp")
        )
    }

    // [spec:pathos:req:windows.dirs.user-app-dirs/test]
    #[test]
    fn basic_app2() {
        let expected = home_dir().unwrap();

        assert_eq!(
            app_data_dir("Special Company/Bad App").unwrap(),
            expected.join("AppData/Roaming/Special Company/Bad App/")
        )
    }

    // [spec:pathos:req:path.absolute.validation+1/test]
    #[test]
    fn relative_path() {
        let badpath = PathBuf::from(r"C:Program Files\Bad Idea");
        assert!(badpath.to_absolute_path_buf().is_err())
    }

    // [spec:pathos:req:path.absolute.validation+1/test]
    #[test]
    fn relative_path2() {
        let badpath = PathBuf::from(r"C:\Program Files\..\Bad Idea");
        assert!(badpath.to_absolute_path_buf().is_err())
    }

    // [spec:pathos:req:path.absolute.file-iri-encoding+1/test]
    // [spec:pathos:sem:path.absolute.prefix-and-root+1/test]
    // [spec:pathos:req:iri.decode.file-scheme/test]
    // [spec:pathos:sem:iri.decode.platform-segments/test]
    #[test]
    fn iri_file() {
        let expected = PathBuf::from(r"C:\Program Files\Bad Idea");
        let iri = expected
            .to_absolute_path_buf()
            .unwrap()
            .to_file_iri()
            .unwrap();
        assert_eq!(expected, iri.to_path_buf().unwrap());
    }

    // [spec:pathos:req:path.absolute.file-iri-encoding+1/test]
    // [spec:pathos:sem:path.absolute.prefix-and-root+1/test]
    // [spec:pathos:req:iri.decode.file-scheme/test]
    // [spec:pathos:sem:iri.decode.platform-segments/test]
    #[test]
    fn iri_unc_path() {
        let expected = PathBuf::from(r"\\?\C:\Program Files\Bad Idea");
        let iri = expected
            .to_absolute_path_buf()
            .unwrap()
            .to_file_iri()
            .unwrap();
        assert_eq!(
            PathBuf::from(r"C:\Program Files\Bad Idea"),
            iri.to_path_buf().unwrap()
        );
    }

    // [spec:pathos:req:iri.decode.file-scheme/test]
    #[test]
    fn iri_container() {
        let expected = crate::iri::Error::InvalidScheme("container".into(), &["file"]);
        let iri = iref::IriBuf::new(
            "container:/AppData/Local/Special%20Company/Bad%20App/log".to_string(),
        )
        .unwrap();

        assert_eq!(
            std::mem::discriminant(&expected),
            std::mem::discriminant(&iri.to_path_buf().unwrap_err())
        );
    }
}
