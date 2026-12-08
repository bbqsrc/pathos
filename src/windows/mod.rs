//! Windows user and system directory resolution backed by Known Folders.

use windirs::FolderId;

use crate::{AbsolutePathBuf, AbsolutePathBufExt, Error};

// [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
pub(crate) fn known_folder(id: FolderId, label: &'static str) -> Result<AbsolutePathBuf, Error> {
    let path = windirs::known_folder_path(id).map_err(|_| Error::NotFound(label))?;
    Ok(path.into_absolute_path_buf()?)
}

// [spec:pathos:def:windows.dirs+1]
pub mod system;
pub mod user;
