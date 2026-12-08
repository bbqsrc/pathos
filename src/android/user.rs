use std::os::{raw::c_char, unix::ffi::OsStrExt};
use std::sync::OnceLock;
use std::{
    ffi::{CStr, OsStr},
    path::{Path, PathBuf},
};

#[allow(dead_code)]
pub(crate) fn user_dirs() -> Result<crate::UserDirs, crate::Error> {
    use crate::AbsolutePathBufExt;
    let base = CONTAINER_PATH
        .get()
        .ok_or(crate::Error::ContainerNotInitialized)?;
    Ok(crate::UserDirs::from_parts(
        base.clone().to_absolute_path_buf()?,
        base.join("files").join("data").to_absolute_path_buf()?,
        base.join("cache").to_absolute_path_buf()?,
    ))
}

#[allow(dead_code)]
pub(crate) fn app_dirs<P: AsRef<Path>>(prefix: P) -> Result<crate::AppDirs, crate::Error> {
    use crate::AbsolutePathBufExt;
    let prefix = prefix.as_ref();
    let base = CONTAINER_PATH
        .get()
        .ok_or(crate::Error::ContainerNotInitialized)?;
    let files = base.join("files");
    let cache = base.join("cache").join(prefix);
    Ok(crate::AppDirs::from_parts(
        files.join("data").join(prefix).to_absolute_path_buf()?,
        files.join("config").join(prefix).to_absolute_path_buf()?,
        cache.clone().to_absolute_path_buf()?,
        files.join("log").join(prefix).to_absolute_path_buf()?,
        cache.join("tmp").to_absolute_path_buf()?,
    ))
}

// [spec:pathos:req:android.container.user-dirs]
#[inline]
pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    CONTAINER_PATH
        .get()
        .expect("no path set for container; call set_container_path.")
        .join("cache")
        .join(prefix)
}

// [spec:pathos:req:android.container.user-dirs]
#[inline]
pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> PathBuf {
    std::env::temp_dir().join(prefix)
}

// [spec:pathos:def:android.container]
pub mod iri {
    use crate::{Error, path::absolute::AbsolutePathBufExt};
    use iref::IriBuf;

    // [spec:pathos:req:android.container.user-dirs]
    #[inline]
    pub fn app_cache_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        let raw = format!("container:/cache/{}/", prefix.as_ref().trim_matches('/'));
        IriBuf::new(raw)
            .map_err(|e| Error::IriConversionFailed(crate::iri::Error::InvalidIri(e.to_string())))
    }

    // [spec:pathos:req:android.container.user-dirs]
    #[inline]
    pub fn app_temporary_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        Ok(super::app_temporary_dir(prefix.as_ref())
            .to_absolute_path_buf()?
            .to_file_iri()?)
    }
}

// [spec:pathos:def:android.container]
// [spec:pathos:sem:android.container.init-ffi]
#[allow(dead_code)]
pub(crate) static CONTAINER_PATH: OnceLock<PathBuf> = OnceLock::new();

/// Initializes the Android container path from a NUL-terminated C string.
///
/// # Safety
///
/// `container_path` must be either null or a valid pointer to a NUL-terminated C string.
// [spec:pathos:sem:android.container.init-ffi]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pathos_set_container_path(container_path: *const c_char) {
    if container_path.is_null() {
        log::error!("Invalid `container_path` passed; no Android container set.");
        return;
    }

    let c_str = unsafe { CStr::from_ptr(container_path) };
    let os_str = OsStr::from_bytes(c_str.to_bytes());
    let path: &Path = os_str.as_ref();

    let _ = CONTAINER_PATH.set(path.to_path_buf());

    log::info!("Container path set to: '{}'", path.display());
}

// [spec:pathos:sem:android.container.init-ffi]
pub fn set_container_path(path: PathBuf) {
    let _ = CONTAINER_PATH.set(path.to_path_buf());
    log::info!("Container path set to: '{}'", path.display());
}
