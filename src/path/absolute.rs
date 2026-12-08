use std::{
    borrow::Cow,
    convert::{TryFrom, TryInto},
    ffi::{OsStr, OsString},
    ops::Deref,
};

use iref::IriBuf;
use percent_encoding::{NON_ALPHANUMERIC, percent_encode};

// [spec:pathos:def:path.absolute]
#[derive(Debug, Clone)]
pub enum TryFromError {
    NotAbsolute,
    ContainsRelComponents,
}

impl std::fmt::Display for TryFromError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TryFromError::NotAbsolute => f.write_str("path not absolute"),
            TryFromError::ContainsRelComponents => {
                f.write_str("contains relative components (i.e. '..' or '.')")
            }
        }
    }
}

impl std::error::Error for TryFromError {}

// [spec:pathos:def:path.absolute]
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq)]
pub struct AbsolutePath(OsStr);

impl Deref for AbsolutePath {
    type Target = std::path::Path;

    fn deref(&self) -> &Self::Target {
        std::path::Path::new(&self.0)
    }
}

impl AsRef<std::path::Path> for AbsolutePath {
    fn as_ref(&self) -> &std::path::Path {
        self.to_path()
    }
}

impl<'a> From<&'a AbsolutePath> for &'a std::path::Path {
    fn from(abs_path: &'a AbsolutePath) -> Self {
        std::path::Path::new(&abs_path.0)
    }
}

// [spec:pathos:req:path.absolute.validation]
impl<'a> TryFrom<&'a std::path::Path> for &'a AbsolutePath {
    type Error = TryFromError;

    fn try_from(value: &'a std::path::Path) -> Result<Self, Self::Error> {
        use std::path::Component;

        if !value.is_absolute() {
            return Err(TryFromError::NotAbsolute);
        }

        let has_rel_components = value
            .components()
            .any(|x| matches!(x, Component::CurDir | Component::ParentDir));

        if has_rel_components {
            return Err(TryFromError::ContainsRelComponents);
        }

        Ok(AbsolutePath::new_unchecked(value))
    }
}

impl AbsolutePath {
    #[inline]
    fn new_unchecked<S: AsRef<OsStr> + ?Sized>(s: &S) -> &AbsolutePath {
        // SAFETY: `AbsolutePath` is `#[repr(transparent)]` over `OsStr`.
        unsafe { &*(s.as_ref() as *const OsStr as *const AbsolutePath) }
    }

    pub fn to_path(&self) -> &std::path::Path {
        std::path::Path::new(&self.0)
    }

    pub fn to_path_buf(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(&self.0)
    }

    pub fn to_absolute_path_buf(&self) -> AbsolutePathBuf {
        AbsolutePathBuf(self.0.to_os_string())
    }

    pub fn to_file_iri(&self) -> Result<IriBuf, crate::iri::Error> {
        file_path(self.to_path())
    }

    pub fn to_iri(&self) -> Result<IriBuf, crate::iri::Error> {
        self.to_file_iri()
    }
}

// [spec:pathos:def:path.absolute]
#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsolutePathBuf(pub(crate) OsString);

impl AsRef<AbsolutePath> for AbsolutePathBuf {
    fn as_ref(&self) -> &AbsolutePath {
        self
    }
}

// [spec:pathos:req:path.absolute.validation]
impl TryFrom<std::path::PathBuf> for AbsolutePathBuf {
    type Error = TryFromError;

    fn try_from(value: std::path::PathBuf) -> Result<Self, Self::Error> {
        use std::path::Component;

        if !value.is_absolute() {
            return Err(TryFromError::NotAbsolute);
        }

        let has_rel_components = value
            .components()
            .any(|x| matches!(x, Component::CurDir | Component::ParentDir));

        if has_rel_components {
            return Err(TryFromError::ContainsRelComponents);
        }

        Ok(AbsolutePathBuf(value.into_os_string()))
    }
}

impl From<AbsolutePathBuf> for std::path::PathBuf {
    fn from(path: AbsolutePathBuf) -> Self {
        std::path::PathBuf::from(path.0)
    }
}

impl Deref for AbsolutePathBuf {
    type Target = AbsolutePath;

    fn deref(&self) -> &Self::Target {
        AbsolutePath::new_unchecked(&self.0)
    }
}

impl AbsolutePathBuf {
    pub fn to_absolute_path(&self) -> &AbsolutePath {
        self
    }

    pub fn to_path(&self) -> &std::path::Path {
        std::path::Path::new(&self.0)
    }

    pub fn to_path_buf(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(&self.0)
    }

    // [spec:pathos:req:path.absolute.file-iri-encoding]
    pub fn to_file_iri(&self) -> Result<IriBuf, crate::iri::Error> {
        file_path(self.to_path())
    }
}

// [spec:pathos:req:path.absolute.file-iri-encoding]
#[inline(always)]
fn os_str_to_cow_str(os_str: &OsStr) -> Cow<'_, str> {
    let bytes = os_str.as_encoded_bytes();
    let iter = percent_encode(bytes, NON_ALPHANUMERIC);
    Cow::Owned(iter.to_string())
}

// [spec:pathos:req:path.absolute.file-iri-encoding]
// [spec:pathos:sem:path.absolute.prefix-and-root]
fn file_path<P: AsRef<std::path::Path>>(path: P) -> Result<IriBuf, crate::iri::Error> {
    use std::path::{Component, Prefix};

    if !path.as_ref().is_absolute() {
        return Err(crate::iri::Error::NotAbsolute);
    }
    let mut parts = vec![Cow::Borrowed("file:/")];
    for c in path.as_ref().components() {
        let part = match c {
            Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Verbatim(verbatim) => os_str_to_cow_str(verbatim),
                Prefix::DeviceNS(_) => return Err(crate::iri::Error::UnsupportedPrefix),
                Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => Cow::Owned(
                    format!("{}/{}", os_str_to_cow_str(server), os_str_to_cow_str(share)),
                ),
                Prefix::Disk(disk) | Prefix::VerbatimDisk(disk) => {
                    Cow::Owned(format!("/{}:", disk as char))
                }
            },
            #[cfg(windows)]
            Component::RootDir => continue,
            #[cfg(unix)]
            Component::RootDir => Cow::Borrowed(""),
            Component::CurDir => return Err(crate::iri::Error::InvalidComponent),
            Component::ParentDir => return Err(crate::iri::Error::InvalidComponent),
            Component::Normal(value) => os_str_to_cow_str(value),
        };
        parts.push(part);
    }
    let input = parts.join("/");

    IriBuf::new(input).map_err(|e| crate::iri::Error::InvalidIri(e.to_string()))
}

// [spec:pathos:def:path.absolute]
pub trait AbsolutePathExt {
    fn to_absolute_path(&self) -> Result<&AbsolutePath, TryFromError>;
}

// [spec:pathos:req:path.absolute.validation]
impl AbsolutePathExt for std::path::Path {
    fn to_absolute_path(&self) -> Result<&AbsolutePath, TryFromError> {
        self.try_into()
    }
}

// [spec:pathos:def:path.absolute]
pub trait AbsolutePathBufExt {
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError>;
}

// [spec:pathos:req:path.absolute.validation]
impl AbsolutePathBufExt for std::path::PathBuf {
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError> {
        self.clone().try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    #[cfg(unix)]
    fn absolute_path_ref_converts_to_iri() {
        use std::path::Path;
        let abs = Path::new("/tmp/pathos").to_absolute_path().unwrap();
        assert_eq!(abs.as_ref(), Path::new("/tmp/pathos"));
        assert_eq!(abs.to_iri().unwrap(), abs.to_file_iri().unwrap());
    }

    #[test]
    fn rejects_relative_and_parent_paths() {
        assert!(
            PathBuf::from("relative/path")
                .to_absolute_path_buf()
                .is_err()
        );
        #[cfg(unix)]
        assert!(PathBuf::from("/tmp/../etc").to_absolute_path_buf().is_err());
    }
}
