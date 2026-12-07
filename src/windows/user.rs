use std::path::{Path, PathBuf};

use crate::{AppDirs as _, Error, UserDirs};
use once_cell::sync::Lazy;

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
static DIRS: Lazy<Result<Dirs, Error>> = Lazy::new(|| Dirs::new());

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
#[inline]
pub(crate) fn home_dir() -> Result<&'static Path, Error> {
    windows_path!(windirs::FolderId::Profile)
        .as_ref()
        .map(|x| &**x)
        .ok_or_else(|| Error::NotFound("Home"))
}

// [spec:pathos:def:windows.dirs]
pub struct Dirs {
    home_dir: &'static Path,
    roaming_dir: PathBuf,
    local_dir: PathBuf,
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
impl UserDirs for Dirs {
    fn new() -> Result<Self, Error> {
        let home_dir = match home_dir() {
            Ok(path) => path,
            Err(e) => return Err(e.clone()),
        };
        let appdata_dir = home_dir.join("AppData");
        let roaming_dir = appdata_dir.join("Roaming");
        let local_dir = appdata_dir.join("Local");

        Ok(Self {
            local_dir,
            roaming_dir,
            home_dir,
        })
    }

    fn home_dir(&self) -> &Path {
        &self.home_dir
    }

    fn data_dir(&self) -> &Path {
        &self.roaming_dir
    }

    fn cache_dir(&self) -> &Path {
        &self.local_dir
    }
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
impl crate::AppDirs for AppDirs {
    fn new<P>(prefix: P) -> Result<Self, Error>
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

    fn create(&self) -> Result<(), Error> {
        let dirs = [
            self.data_dir(),
            self.config_dir(),
            self.cache_dir(),
            self.temporary_dir(),
            self.log_dir(),
        ];

        for dir in dirs.iter() {
            std::fs::create_dir_all(dir).map_err(|e| {
                Error::CreateDirectoryFailed(eieio::Error::from(e), dir.to_path_buf())
            })?;
        }
        // TODO: set tmp writable only by creator.

        Ok(())
    }

    fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    fn log_dir(&self) -> &Path {
        &self.log_dir
    }

    fn temporary_dir(&self) -> &Path {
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
    use crate::path::absolute::AbsolutePathBufExt;
    use crate::Error;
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
        let user = whoami::username();
        let expected = PathBuf::from(format!(r"C:\Users\{}\", &user));

        assert_eq!(
            app_temporary_dir("Special Company/Bad App").unwrap(),
            expected.join("AppData/Local/Special Company/Bad App/cache/tmp")
        )
    }

    // [spec:pathos:req:windows.dirs.user-app-dirs/test]
    #[test]
    fn basic_app2() {
        let user = whoami::username();
        let expected = PathBuf::from(format!(r"C:\Users\{}\", &user));

        assert_eq!(
            app_data_dir("Special Company/Bad App").unwrap(),
            expected.join("AppData/Roaming/Special Company/Bad App/")
        )
    }

    // [spec:pathos:req:path.absolute.validation/test]
    #[test]
    fn relative_path() {
        let badpath = PathBuf::from(r"C:Program Files\Bad Idea");
        assert!(badpath.to_absolute_path_buf().is_err())
    }

    // [spec:pathos:req:path.absolute.validation/test]
    #[test]
    fn relative_path2() {
        let badpath = PathBuf::from(r"C:\Program Files\..\Bad Idea");
        println!("{:?}", badpath);
        assert!(badpath.to_absolute_path_buf().is_err())
    }

    // [spec:pathos:req:path.absolute.file-iri-encoding/test]
    // [spec:pathos:sem:path.absolute.prefix-and-root/test]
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

    // [spec:pathos:req:path.absolute.file-iri-encoding/test]
    // [spec:pathos:sem:path.absolute.prefix-and-root/test]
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
        let iri =
            iref::IriBuf::new("container:/AppData/Local/Special%20Company/Bad%20App/log").unwrap();

        assert_eq!(
            std::mem::discriminant(&expected),
            std::mem::discriminant(&iri.to_path_buf().unwrap_err())
        );
    }
}
