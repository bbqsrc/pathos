//! macOS user and system directory resolution backed by `NSFileManager`.

use std::path::PathBuf;

use objc2_foundation::{NSFileManager, NSSearchPathDirectory, NSSearchPathDomainMask};

use crate::{AbsolutePathBuf, AbsolutePathBufExt, Error};

// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
pub(crate) fn search_path(
    directory: NSSearchPathDirectory,
    domain: NSSearchPathDomainMask,
    extra: Option<&str>,
    label: &'static str,
) -> Result<AbsolutePathBuf, Error> {
    let fm = NSFileManager::defaultManager();
    let ns_url = fm
        .URLForDirectory_inDomain_appropriateForURL_create_error(directory, domain, None, false)
        .map_err(|_| Error::NotFound(label))?;
    let ns_string = ns_url.path().ok_or(Error::NotFound(label))?;
    let base = PathBuf::from(ns_string.to_string()).into_absolute_path_buf()?;
    match extra {
        Some(sub) => Ok(base.join_relative(sub)?),
        None => Ok(base),
    }
}

// [spec:pathos:def:macos.dirs+1]
pub mod system;
pub mod user;
