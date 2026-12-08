//! Validated absolute path types ([`AbsolutePath`] and [`AbsolutePathBuf`])
//! that guarantee paths are absolute and free of `.` / `..` relative segments.

use std::{
    borrow::{Borrow, Cow},
    convert::{TryFrom, TryInto},
    ffi::{OsStr, OsString},
    fmt,
    ops::Deref,
    path::{Component, Path, PathBuf, Prefix},
};

use iref::IriBuf;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_encode};

// RFC 3986 unreserved characters (`ALPHA / DIGIT / "-" / "." / "_" / "~"`) remain unencoded.
pub(crate) const PATH_SEGMENT_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Error returned when a path fails absolute-path validation.
// [spec:pathos:def:path.absolute+1]
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TryFromError {
    /// The input path was not absolute on the current platform.
    NotAbsolute,
    /// The input path contained `.`, `..`, or non-normal relative components.
    ContainsRelComponents,
}

impl fmt::Display for TryFromError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryFromError::NotAbsolute => f.write_str("path not absolute"),
            TryFromError::ContainsRelComponents => {
                f.write_str("contains relative components (i.e. '..' or '.')")
            }
        }
    }
}

impl std::error::Error for TryFromError {}

/// Borrowed slice of a validated absolute path (analogous to [`Path`]).
///
/// Guaranteed to be absolute and contain no `.` or `..` components.
///
/// ```
/// use std::path::Path;
/// use pathos::AbsolutePathExt;
///
/// #[cfg(unix)]
/// {
///     let abs = Path::new("/tmp/my-app").to_absolute_path()?;
///     let child = abs.join_relative("data/settings.toml")?;
///     assert_eq!(child.to_file_iri()?.as_str(), "file:///tmp/my-app/data/settings.toml");
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
// [spec:pathos:def:path.absolute+1]
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbsolutePath(OsStr);

impl Deref for AbsolutePath {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        Path::new(&self.0)
    }
}

impl AsRef<Path> for AbsolutePath {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl AsRef<OsStr> for AbsolutePath {
    fn as_ref(&self) -> &OsStr {
        &self.0
    }
}

impl ToOwned for AbsolutePath {
    type Owned = AbsolutePathBuf;

    fn to_owned(&self) -> Self::Owned {
        AbsolutePathBuf(self.0.to_os_string())
    }
}

impl fmt::Display for AbsolutePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_path().display().fmt(f)
    }
}

impl<'a> From<&'a AbsolutePath> for &'a Path {
    fn from(abs_path: &'a AbsolutePath) -> Self {
        Path::new(&abs_path.0)
    }
}

// [spec:pathos:req:path.absolute.validation+1]
impl<'a> TryFrom<&'a Path> for &'a AbsolutePath {
    type Error = TryFromError;

    fn try_from(value: &'a Path) -> Result<Self, Self::Error> {
        validate_absolute(value)?;
        Ok(AbsolutePath::new_unchecked(value))
    }
}

fn validate_absolute(value: &Path) -> Result<(), TryFromError> {
    if !value.is_absolute() {
        return Err(TryFromError::NotAbsolute);
    }

    if value
        .components()
        .any(|x| matches!(x, Component::CurDir | Component::ParentDir))
    {
        return Err(TryFromError::ContainsRelComponents);
    }

    Ok(())
}

impl AbsolutePath {
    #[inline]
    fn new_unchecked<S: AsRef<OsStr> + ?Sized>(s: &S) -> &AbsolutePath {
        // SAFETY: `AbsolutePath` is `#[repr(transparent)]` over `OsStr`.
        unsafe { &*(s.as_ref() as *const OsStr as *const AbsolutePath) }
    }

    /// Returns this path as a standard [`Path`] slice.
    pub fn to_path(&self) -> &Path {
        Path::new(&self.0)
    }

    /// Allocates a standard owned [`PathBuf`] copy of this path.
    pub fn to_path_buf(&self) -> PathBuf {
        PathBuf::from(&self.0)
    }

    /// Clones this borrowed path into an owned [`AbsolutePathBuf`].
    pub fn to_absolute_path_buf(&self) -> AbsolutePathBuf {
        AbsolutePathBuf(self.0.to_os_string())
    }

    /// Appends a relative path composed strictly of normal segments.
    ///
    /// Rejects rooted paths, prefixes, `.`, and `..` components with
    /// [`TryFromError::ContainsRelComponents`].
    // [spec:pathos:req:path.absolute.validation+1]
    pub fn join_relative<P: AsRef<Path>>(&self, path: P) -> Result<AbsolutePathBuf, TryFromError> {
        let rel = path.as_ref();
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err(TryFromError::ContainsRelComponents);
        }
        let joined = self.to_path().join(rel);
        Ok(AbsolutePathBuf(joined.into_os_string()))
    }

    /// Encodes this path as an RFC 3986 `file:` IRI.
    // [spec:pathos:req:path.absolute.file-iri-encoding+1]
    pub fn to_file_iri(&self) -> Result<IriBuf, crate::iri::Error> {
        file_path(self.to_path())
    }

    /// Encodes this path as a portable IRI: `container:` when inside the
    /// active Android or iOS app container, and `file:` otherwise.
    pub fn to_iri(&self) -> Result<IriBuf, crate::iri::Error> {
        crate::iri::encode_portable_iri(self)
    }
}

/// Owned, validated absolute path (analogous to [`PathBuf`]).
// [spec:pathos:def:path.absolute+1]
#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbsolutePathBuf(pub(crate) OsString);

// [spec:pathos:req:path.absolute.validation+1]
impl TryFrom<PathBuf> for AbsolutePathBuf {
    type Error = TryFromError;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        validate_absolute(&value)?;
        Ok(AbsolutePathBuf(value.into_os_string()))
    }
}

impl From<AbsolutePathBuf> for PathBuf {
    fn from(path: AbsolutePathBuf) -> Self {
        PathBuf::from(path.0)
    }
}

impl Deref for AbsolutePathBuf {
    type Target = AbsolutePath;

    fn deref(&self) -> &Self::Target {
        AbsolutePath::new_unchecked(&self.0)
    }
}

impl AsRef<AbsolutePath> for AbsolutePathBuf {
    fn as_ref(&self) -> &AbsolutePath {
        self
    }
}

impl AsRef<Path> for AbsolutePathBuf {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl AsRef<OsStr> for AbsolutePathBuf {
    fn as_ref(&self) -> &OsStr {
        &self.0
    }
}

impl Borrow<AbsolutePath> for AbsolutePathBuf {
    fn borrow(&self) -> &AbsolutePath {
        self
    }
}

impl fmt::Display for AbsolutePathBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_path().display().fmt(f)
    }
}

impl AbsolutePathBuf {
    pub fn to_absolute_path(&self) -> &AbsolutePath {
        self
    }

    pub fn to_path(&self) -> &Path {
        Path::new(&self.0)
    }

    pub fn to_path_buf(&self) -> PathBuf {
        PathBuf::from(&self.0)
    }

    pub fn into_path_buf(self) -> PathBuf {
        PathBuf::from(self.0)
    }
}

// [spec:pathos:req:path.absolute.file-iri-encoding+1]
#[inline(always)]
pub(crate) fn encode_path_segment(os_str: &OsStr) -> Cow<'_, str> {
    let bytes = os_str.as_encoded_bytes();
    Cow::Owned(percent_encode(bytes, PATH_SEGMENT_ENCODE_SET).to_string())
}

#[allow(dead_code)]
pub(crate) fn build_container_iri(
    base_segments: &[&str],
    prefix: &Path,
    trailing: &[&str],
) -> Result<IriBuf, crate::Error> {
    let prefix = crate::validate_prefix(prefix)?;
    let mut segments: Vec<String> = base_segments
        .iter()
        .map(|s| encode_path_segment(OsStr::new(s)).into_owned())
        .collect();
    for component in prefix.components() {
        if let Component::Normal(seg) = component {
            segments.push(encode_path_segment(seg).into_owned());
        }
    }
    for seg in trailing {
        segments.push(encode_path_segment(OsStr::new(seg)).into_owned());
    }
    let raw = if segments.is_empty() {
        "container:/".to_string()
    } else {
        format!("container:/{}/", segments.join("/"))
    };
    IriBuf::new(raw).map_err(|e| {
        crate::Error::IriConversionFailed(crate::iri::Error::InvalidIri(e.to_string()))
    })
}

// [spec:pathos:req:path.absolute.file-iri-encoding+1]
// [spec:pathos:sem:path.absolute.prefix-and-root+1]
fn file_path<P: AsRef<Path>>(path: P) -> Result<IriBuf, crate::iri::Error> {
    if !path.as_ref().is_absolute() {
        return Err(crate::iri::Error::NotAbsolute);
    }

    let mut parts = vec![Cow::Borrowed("file:/")];
    for c in path.as_ref().components() {
        let part = match c {
            Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Verbatim(verbatim) => encode_path_segment(verbatim),
                Prefix::DeviceNS(_) => return Err(crate::iri::Error::UnsupportedPrefix),
                Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                    Cow::Owned(format!(
                        "{}/{}",
                        encode_path_segment(server),
                        encode_path_segment(share)
                    ))
                }
                Prefix::Disk(disk) | Prefix::VerbatimDisk(disk) => {
                    Cow::Owned(format!("/{}:", disk as char))
                }
            },
            #[cfg(windows)]
            Component::RootDir => continue,
            #[cfg(unix)]
            Component::RootDir => Cow::Borrowed(""),
            Component::CurDir | Component::ParentDir => {
                return Err(crate::iri::Error::InvalidComponent);
            }
            Component::Normal(value) => encode_path_segment(value),
        };
        parts.push(part);
    }

    let input = parts.join("/");
    IriBuf::new(input).map_err(|e| crate::iri::Error::InvalidIri(e.to_string()))
}

// [spec:pathos:def:path.absolute+1]
pub trait AbsolutePathExt {
    fn to_absolute_path(&self) -> Result<&AbsolutePath, TryFromError>;
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError>;
}

// [spec:pathos:req:path.absolute.validation+1]
impl AbsolutePathExt for Path {
    fn to_absolute_path(&self) -> Result<&AbsolutePath, TryFromError> {
        self.try_into()
    }

    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError> {
        self.to_path_buf().try_into()
    }
}

// [spec:pathos:def:path.absolute+1]
pub trait AbsolutePathBufExt {
    fn into_absolute_path_buf(self) -> Result<AbsolutePathBuf, TryFromError>;
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError>;
}

// [spec:pathos:req:path.absolute.validation+1]
impl AbsolutePathBufExt for PathBuf {
    fn into_absolute_path_buf(self) -> Result<AbsolutePathBuf, TryFromError> {
        self.try_into()
    }

    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, TryFromError> {
        self.clone().try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [spec:pathos:def:path.absolute+1/test]
    #[test]
    #[cfg(unix)]
    fn absolute_path_traits_and_conversions() {
        use std::collections::HashSet;
        let raw = Path::new("/tmp/pathos-demo");
        let abs_ref = raw.to_absolute_path().unwrap();
        let owned = abs_ref.to_owned();
        assert_eq!(abs_ref, owned.borrow());
        assert_eq!(format!("{abs_ref}"), "/tmp/pathos-demo");
        assert_eq!(format!("{owned}"), "/tmp/pathos-demo");
        assert_eq!(owned.as_ref() as &Path, raw);
        assert_eq!(owned.as_ref() as &OsStr, raw.as_os_str());
        assert_eq!(PathBuf::from(owned.clone()), raw.to_path_buf());
        assert_eq!(owned.clone().into_path_buf(), raw.to_path_buf());
        assert_eq!(raw.to_absolute_path_buf().unwrap(), owned);
        assert_eq!(raw.to_path_buf().into_absolute_path_buf().unwrap(), owned);

        let mut set = HashSet::new();
        set.insert(owned.clone());
        assert!(set.contains(abs_ref));
        assert_eq!(crate::path::PATH_SEP_STR, "/");
        assert_eq!(crate::path::PATH_SEP_CHAR, '/');
    }

    // [spec:pathos:req:path.absolute.validation+1/test]
    #[test]
    fn validation_and_join_relative_rules() {
        assert_eq!(
            PathBuf::from("relative/path").to_absolute_path_buf(),
            Err(TryFromError::NotAbsolute)
        );

        #[cfg(unix)]
        {
            assert_eq!(
                PathBuf::from("/tmp/../etc").to_absolute_path_buf(),
                Err(TryFromError::ContainsRelComponents)
            );
            let base = Path::new("/var/lib").to_absolute_path().unwrap();
            let child = base.join_relative("my-app/db.sqlite").unwrap();
            assert_eq!(child.to_path(), Path::new("/var/lib/my-app/db.sqlite"));
            assert_eq!(
                base.join_relative("../escape"),
                Err(TryFromError::ContainsRelComponents)
            );
            assert_eq!(
                base.join_relative("/etc/passwd"),
                Err(TryFromError::ContainsRelComponents)
            );
        }
    }

    // [spec:pathos:req:path.absolute.file-iri-encoding+1/test]
    // [spec:pathos:sem:path.absolute.prefix-and-root+1/test]
    #[test]
    #[cfg(unix)]
    fn file_iri_preserves_unreserved_and_encodes_specials() {
        let abs = Path::new("/Users/brendan/.config/my-app_v1.0~beta/bad dir#1")
            .to_absolute_path()
            .unwrap();
        let iri = abs.to_file_iri().unwrap();
        assert_eq!(
            iri.as_str(),
            "file:///Users/brendan/.config/my-app_v1.0~beta/bad%20dir%231"
        );
        assert_eq!(abs.to_iri().unwrap(), iri);
    }
}
