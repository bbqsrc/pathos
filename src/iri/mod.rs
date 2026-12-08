//! Portable `file:` and `container:` IRI decoding helpers.
//!
//! Implementors of [`IriExt`] (`iref::Iri` and `iref::IriBuf`) convert
//! percent-encoded `file:` IRIs — and `container:` IRIs on Android and iOS —
//! into validated [`AbsolutePathBuf`] or [`PathBuf`] values, rejecting `.` /
//! `..` traversal segments and embedded NUL bytes.
//!
//! ```
//! use pathos::iref::Iri;
//! use pathos::IriExt;
//!
//! #[cfg(unix)]
//! {
//!     let iri = Iri::new("file:///tmp/my%20app/data.db")?;
//!     let path = iri.to_absolute_path_buf()?;
//!     assert_eq!(path.to_path(), std::path::Path::new("/tmp/my app/data.db"));
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::{
    borrow::Cow,
    ffi::OsString,
    path::{Component, Path, PathBuf},
};

use iref::{Iri, IriBuf};
use percent_encoding::percent_decode_str;

use crate::path::absolute::{AbsolutePath, AbsolutePathBuf, TryFromError, encode_path_segment};

/// Extension methods for decoding borrowed or owned IRIs into native paths.
// [spec:pathos:def:iri.decode+1]
pub trait IriExt {
    /// Decodes the IRI into a validated [`AbsolutePathBuf`].
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error>;

    /// Decodes the IRI into a standard [`PathBuf`].
    fn to_path_buf(&self) -> Result<PathBuf, Error> {
        self.to_absolute_path_buf()
            .map(AbsolutePathBuf::into_path_buf)
    }
}

/// Compatibility supertrait implemented for all [`IriExt`] types.
// [spec:pathos:def:iri.decode+1]
pub trait IriBufExt: IriExt {}

impl<T: IriExt + ?Sized> IriBufExt for T {}

// [spec:pathos:req:iri.decode.file-scheme+1]
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl IriExt for Iri {
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error> {
        resolve_file_iri(self)
    }
}

// [spec:pathos:req:iri.decode.container-scheme+1]
#[cfg(any(target_os = "android", target_os = "ios"))]
impl IriExt for Iri {
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error> {
        match self.scheme().as_str() {
            "file" => resolve_file_iri(self),
            "container" => resolve_container_iri(&container_path()?, self),
            unhandled => Err(Error::InvalidScheme(
                unhandled.to_string(),
                &["file", "container"],
            )),
        }
    }
}

impl IriExt for IriBuf {
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error> {
        self.as_iri().to_absolute_path_buf()
    }
}

// [spec:pathos:req:iri.decode.container-scheme+1]
#[cfg(target_os = "android")]
#[inline(always)]
fn container_path() -> Result<AbsolutePathBuf, Error> {
    crate::android::user::container_path().map_err(|e| Error::UnresolvableContainer(e.to_string()))
}

// [spec:pathos:req:iri.decode.container-scheme+1]
#[cfg(target_os = "ios")]
#[inline(always)]
fn container_path() -> Result<AbsolutePathBuf, Error> {
    crate::ios::user::home_dir()
        .map_err(|_| Error::UnresolvableContainer("Could not resolve home directory".into()))
}

// [spec:pathos:req:iri.decode.container-scheme+1]
pub(crate) fn encode_portable_iri(path: &AbsolutePath) -> Result<IriBuf, Error> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let container = container_path().ok();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let container: Option<AbsolutePathBuf> = None;

    encode_portable_iri_with_container(path, container.as_deref())
}

// [spec:pathos:req:iri.decode.container-scheme+1]
fn encode_portable_iri_with_container(
    path: &AbsolutePath,
    container: Option<&AbsolutePath>,
) -> Result<IriBuf, Error> {
    if let Some(root) = container
        && let Ok(rel) = path.to_path().strip_prefix(root.to_path())
    {
        let mut encoded = Vec::new();
        for component in rel.components() {
            match component {
                Component::Normal(seg) => encoded.push(encode_path_segment(seg).into_owned()),
                Component::CurDir | Component::ParentDir => return Err(Error::InvalidComponent),
                _ => {}
            }
        }
        let raw = if encoded.is_empty() {
            "container:/".to_string()
        } else {
            format!("container:/{}", encoded.join("/"))
        };
        return IriBuf::new(raw).map_err(|e| Error::InvalidIri(e.to_string()));
    }
    path.to_file_iri()
}

/// Errors produced when encoding or decoding portable path IRIs.
// [spec:pathos:def:iri.decode+1]
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Decoded IRI bytes are not valid for platform OS strings.")]
    InvalidEncoding,

    #[error("Path must not contain parent or current directory components (e.g. `.` or `..`)")]
    InvalidComponent,

    #[error("Unsupported prefix.")]
    UnsupportedPrefix,

    #[error("Relative paths cannot be converted into file:// IRIs.")]
    NotAbsolute,

    #[error("Failed to parse input as an IRI: {0}")]
    InvalidIri(String),

    #[error("IRI does not have a supported scheme. Got: '{0}', Supported: {1:?}")]
    InvalidScheme(String, &'static [&'static str]),

    #[error("Could not resolve container to path: {0}")]
    UnresolvableContainer(String),
}

fn bytes_to_os_string(bytes: Vec<u8>) -> Result<OsString, Error> {
    if bytes.contains(&0) {
        return Err(Error::InvalidEncoding);
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes)
            .map(OsString::from)
            .map_err(|_| Error::InvalidEncoding)
    }
}

fn decode_segment(raw_segment: &str) -> Result<OsString, Error> {
    if raw_segment == "." || raw_segment == ".." {
        return Err(Error::InvalidComponent);
    }
    let bytes: Cow<'_, [u8]> = percent_decode_str(raw_segment).into();
    if bytes.as_ref() == b"." || bytes.as_ref() == b".." {
        return Err(Error::InvalidComponent);
    }
    bytes_to_os_string(bytes.into_owned())
}

fn validate_decoded(os_string: OsString) -> Result<AbsolutePathBuf, Error> {
    PathBuf::from(os_string).try_into().map_err(|e| match e {
        TryFromError::NotAbsolute => Error::NotAbsolute,
        TryFromError::ContainsRelComponents => Error::InvalidComponent,
    })
}

// [spec:pathos:req:iri.decode.file-scheme+1]
// [spec:pathos:sem:iri.decode.platform-segments+1]
#[cfg_attr(unix, allow(dead_code))]
fn assemble_windows_file_path(iri: &Iri) -> Result<OsString, Error> {
    let mut segments = Vec::new();
    for segment in iri.path().segments() {
        let s = segment.as_str();
        if s.is_empty() {
            continue;
        }
        segments.push(decode_segment(s)?);
    }

    let unc_host = iri
        .authority()
        .map(|a| a.host().as_str())
        .filter(|h| !h.is_empty() && !h.eq_ignore_ascii_case("localhost"));

    if let Some(host) = unc_host {
        if segments.is_empty() {
            return Err(Error::NotAbsolute);
        }
        let decoded_host = decode_segment(host)?;
        let mut os_string = OsString::from(r"\\");
        os_string.push(decoded_host);
        for seg in segments {
            os_string.push(r"\");
            os_string.push(seg);
        }
        return Ok(os_string);
    }

    let mut iter = segments.into_iter();
    let first = iter.next().ok_or(Error::NotAbsolute)?;
    let mut os_string = first;
    for seg in iter {
        os_string.push(r"\");
        os_string.push(seg);
    }
    Ok(os_string)
}

// [spec:pathos:req:iri.decode.file-scheme+1]
// [spec:pathos:sem:iri.decode.platform-segments+1]
#[inline]
fn resolve_file_iri(iri: &Iri) -> Result<AbsolutePathBuf, Error> {
    if iri.scheme() != "file" {
        return Err(Error::InvalidScheme(iri.scheme().to_string(), &["file"]));
    }

    #[cfg(windows)]
    {
        let os_string = assemble_windows_file_path(iri)?;
        validate_decoded(os_string)
    }

    #[cfg(not(windows))]
    {
        if iri.path().first().is_none() {
            return Err(Error::NotAbsolute);
        }

        let mut os_string = OsString::new();
        let sep = std::path::MAIN_SEPARATOR.to_string();
        for segment in iri.path().segments() {
            let decoded = decode_segment(segment.as_str())?;
            os_string.push(&sep);
            os_string.push(decoded);
        }

        validate_decoded(os_string)
    }
}

// [spec:pathos:req:iri.decode.container-scheme+1]
// [spec:pathos:sem:iri.decode.platform-segments+1]
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
fn resolve_container_iri(prefix: &AbsolutePath, iri: &Iri) -> Result<AbsolutePathBuf, Error> {
    let mut os_string = prefix.to_path_buf().into_os_string();
    let sep = std::path::MAIN_SEPARATOR.to_string();

    for segment in iri.path().segments() {
        let raw = segment.as_str();
        if raw.is_empty() {
            continue;
        }
        let decoded = decode_segment(raw)?;
        if Path::new(&decoded).is_absolute() {
            return Err(Error::InvalidComponent);
        }
        os_string.push(&sep);
        os_string.push(decoded);
    }

    validate_decoded(os_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::absolute::AbsolutePathBufExt;

    // [spec:pathos:def:iri.decode+1/test]
    // [spec:pathos:req:iri.decode.file-scheme+1/test]
    // [spec:pathos:sem:iri.decode.platform-segments+1/test]
    #[test]
    #[cfg(unix)]
    fn file_iri() {
        let iri = IriBuf::new("file:///Library/Caches/Pahkat".to_string()).unwrap();
        let value = iri.to_path_buf().unwrap();
        assert_eq!(value, PathBuf::from("/Library/Caches/Pahkat"));

        let legacy = Iri::new("file:///Users/brendan/%2Econfig/my%2Dapp%5F1%2E0").unwrap();
        assert_eq!(
            legacy.to_absolute_path_buf().unwrap().to_path(),
            Path::new("/Users/brendan/.config/my-app_1.0")
        );

        let traversal = Iri::new("file:///tmp/%2E%2E/etc/passwd").unwrap();
        assert_eq!(
            traversal.to_absolute_path_buf(),
            Err(Error::InvalidComponent)
        );
        let raw_dotdot = Iri::new("file:///tmp/../etc").unwrap();
        assert_eq!(
            raw_dotdot.to_absolute_path_buf(),
            Err(Error::InvalidComponent)
        );

        let nul = Iri::new("file:///tmp/bad%00name").unwrap();
        assert_eq!(nul.to_absolute_path_buf(), Err(Error::InvalidEncoding));
    }

    // [spec:pathos:def:iri.decode+1/test]
    // [spec:pathos:req:iri.decode.file-scheme+1/test]
    // [spec:pathos:sem:iri.decode.platform-segments+1/test]
    #[test]
    #[cfg(windows)]
    fn file_iri() {
        let iri = IriBuf::new("file:///C:/ProgramData/Pahkat/cache".to_string()).unwrap();
        let value = iri.to_path_buf().unwrap();
        assert_eq!(value, PathBuf::from(r"C:\ProgramData\Pahkat\cache"));
    }

    // [spec:pathos:req:iri.decode.file-scheme+1/test]
    // [spec:pathos:sem:iri.decode.platform-segments+1/test]
    #[test]
    fn windows_unc_and_drive_assembly() {
        let unc = Iri::new("file://fileserver/shared%20docs/dir/file.txt").unwrap();
        assert_eq!(
            assemble_windows_file_path(unc).unwrap(),
            OsString::from(r"\\fileserver\shared docs\dir\file.txt")
        );

        let drive = Iri::new("file:///C:/Program%20Files/my-app_1.0").unwrap();
        assert_eq!(
            assemble_windows_file_path(drive).unwrap(),
            OsString::from(r"C:\Program Files\my-app_1.0")
        );

        let localhost = Iri::new("file://localhost/C:/Data").unwrap();
        assert_eq!(
            assemble_windows_file_path(localhost).unwrap(),
            OsString::from(r"C:\Data")
        );

        let unc_traversal = Iri::new("file://srv/share/%2E%2E/secret").unwrap();
        assert_eq!(
            assemble_windows_file_path(unc_traversal),
            Err(Error::InvalidComponent)
        );
    }

    // [spec:pathos:req:iri.decode.container-scheme+1/test]
    // [spec:pathos:sem:iri.decode.platform-segments+1/test]
    #[test]
    #[cfg(unix)]
    fn container_scheme_roundtrip_and_escape_rejection() {
        use crate::path::absolute::AbsolutePathExt;

        let root = Path::new("/var/mobile/Containers/Data/App-UUID")
            .to_absolute_path()
            .unwrap();
        let inside = root
            .join_relative("Library/Application Support/My App/db.sqlite")
            .unwrap();
        let outside = Path::new("/tmp/other.txt").to_absolute_path().unwrap();

        let portable = encode_portable_iri_with_container(&inside, Some(root)).unwrap();
        assert_eq!(
            portable.as_str(),
            "container:/Library/Application%20Support/My%20App/db.sqlite"
        );
        assert_eq!(resolve_container_iri(root, &portable).unwrap(), inside);

        let root_iri = encode_portable_iri_with_container(root, Some(root)).unwrap();
        assert_eq!(root_iri.as_str(), "container:/");
        assert_eq!(
            resolve_container_iri(root, &root_iri).unwrap(),
            root.to_owned()
        );

        let fallback = encode_portable_iri_with_container(outside, Some(root)).unwrap();
        assert_eq!(fallback.as_str(), "file:///tmp/other.txt");

        let escape = Iri::new("container:/Library/%2E%2E/%2E%2E/etc/passwd").unwrap();
        assert_eq!(
            resolve_container_iri(root, escape),
            Err(Error::InvalidComponent)
        );
    }

    // [spec:pathos:req:path.absolute.validation+1/test]
    #[test]
    fn iri_from_path() {
        let path = PathBuf::from("///////Library/Caches/Pahkat").to_absolute_path_buf();
        #[cfg(windows)]
        assert!(path.is_err());
        #[cfg(unix)]
        assert_eq!(
            path.unwrap().to_path_buf(),
            PathBuf::from("/Library/Caches/Pahkat")
        );

        let path = PathBuf::from(r"C:\ProgramData\Pahkat\logs").to_absolute_path_buf();
        #[cfg(windows)]
        assert!(path.is_ok());
        #[cfg(unix)]
        assert!(path.is_err());
    }

    #[test]
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn rejects_non_file_scheme() {
        let iri = IriBuf::new("https://example.com/foo".to_string()).unwrap();
        assert_eq!(
            iri.to_path_buf(),
            Err(Error::InvalidScheme("https".into(), &["file"]))
        );
    }

    #[test]
    fn rejects_empty_file_path() {
        let iri = IriBuf::new("file:".to_string()).unwrap();
        assert_eq!(iri.to_path_buf(), Err(Error::NotAbsolute));
    }

    #[test]
    #[cfg(unix)]
    fn borrowed_iri_decodes_to_absolute_path() {
        let iri = Iri::new("file:///tmp/pathos").unwrap();
        let abs = iri.to_absolute_path_buf().unwrap();
        assert_eq!(abs.to_path(), Path::new("/tmp/pathos"));
        assert_eq!(iri.to_path_buf().unwrap(), PathBuf::from("/tmp/pathos"));
    }
}
