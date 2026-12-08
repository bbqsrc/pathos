use std::path::Path;

use windirs::FolderId;

use crate::{AbsolutePath, AbsolutePathBuf, Error};

use super::known_folder;

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
#[inline]
pub fn home_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::Profile, "Home")
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
#[inline]
pub fn roaming_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::RoamingAppData, "RoamingAppData")
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
#[inline]
pub fn local_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::LocalAppData, "LocalAppData")
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
#[inline]
pub fn data_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::RoamingAppData, "RoamingAppData")
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
#[inline]
pub fn cache_dir() -> Result<AbsolutePathBuf, Error> {
    known_folder(FolderId::LocalAppData, "LocalAppData")
}

// [spec:pathos:def:windows.dirs+1]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    home_dir: AbsolutePathBuf,
    roaming_dir: AbsolutePathBuf,
    local_dir: AbsolutePathBuf,
}

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
impl Dirs {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            home_dir: home_dir()?,
            roaming_dir: roaming_dir()?,
            local_dir: local_dir()?,
        })
    }

    pub fn home_dir(&self) -> &AbsolutePath {
        &self.home_dir
    }

    pub fn roaming_dir(&self) -> &AbsolutePath {
        &self.roaming_dir
    }

    pub fn local_dir(&self) -> &AbsolutePath {
        &self.local_dir
    }

    pub fn data_dir(&self) -> &AbsolutePath {
        &self.roaming_dir
    }

    pub fn cache_dir(&self) -> &AbsolutePath {
        &self.local_dir
    }
}

pub(crate) fn user_dirs() -> Result<crate::UserDirs, Error> {
    let d = Dirs::new()?;
    Ok(crate::UserDirs::from_parts(
        d.home_dir,
        d.roaming_dir,
        d.local_dir,
    ))
}

// [spec:pathos:req:windows.dirs.user-app-dirs+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, Error> {
    let prefix = crate::validate_prefix(prefix.as_ref())?;
    let dirs = Dirs::new()?;
    let data_dir = dirs.data_dir().join_relative(prefix)?;
    let config_dir = data_dir.join_relative("config")?;
    let log_dir = data_dir.join_relative("log")?;
    let cache_dir = dirs
        .cache_dir()
        .join_relative(prefix)?
        .join_relative("cache")?;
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
// [spec:pathos:req:windows.dirs.user-app-dirs+1]
crate::define_app_dir_shorthands!();

#[cfg(all(windows, test))]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::iri::IriBufExt;
    use crate::path::absolute::AbsolutePathBufExt;

    // [spec:pathos:def:windows.dirs+1/test]
    // [spec:pathos:sem:windows.dirs.known-folder-user-layout+1/test]
    #[test]
    fn user_base_dirs_resolve_known_folders() {
        let dirs = Dirs::new().unwrap();
        assert_eq!(dirs, dirs.clone());
        assert_eq!(dirs.home_dir(), home_dir().unwrap().as_ref());
        assert_eq!(dirs.roaming_dir(), roaming_dir().unwrap().as_ref());
        assert_eq!(dirs.data_dir(), data_dir().unwrap().as_ref());
        assert_eq!(dirs.local_dir(), local_dir().unwrap().as_ref());
        assert_eq!(dirs.cache_dir(), cache_dir().unwrap().as_ref());
    }

    // [spec:pathos:req:windows.dirs.user-app-dirs+1/test]
    #[test]
    fn basic_app() {
        let prefix = "Special Company/Bad App";
        let app = AppDirs::new(prefix).unwrap();
        assert_eq!(app, app.clone());
        assert!(!app.temporary_dir().exists());
        assert_eq!(
            app_temporary_dir(prefix).unwrap(),
            local_dir()
                .unwrap()
                .join_relative("Special Company/Bad App/cache/tmp")
                .unwrap()
        );
    }

    // [spec:pathos:req:windows.dirs.user-app-dirs+1/test]
    #[test]
    fn basic_app2() {
        let prefix = "Special Company/Bad App";
        assert_eq!(
            app_data_dir(prefix).unwrap(),
            roaming_dir()
                .unwrap()
                .join_relative("Special Company/Bad App")
                .unwrap()
        );
        assert!(iri::app_data_dir(prefix).is_ok());
        assert!(iri::app_config_dir(prefix).is_ok());
        assert!(iri::app_cache_dir(prefix).is_ok());
        assert!(iri::app_log_dir(prefix).is_ok());
        assert!(iri::app_temporary_dir(prefix).is_ok());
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
        assert_eq!(expected, IriBufExt::to_path_buf(&iri).unwrap());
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
            IriBufExt::to_path_buf(&iri).unwrap()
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
            std::mem::discriminant(&IriBufExt::to_path_buf(&iri).unwrap_err())
        );
    }
}
