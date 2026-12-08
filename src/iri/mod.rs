use std::{borrow::Cow, ffi::OsString, path::PathBuf};

use iref::{Iri, IriBuf};
use percent_encoding::percent_decode_str;

use crate::path::absolute::AbsolutePathBuf;

pub trait IriExt {
    fn to_path_buf(&self) -> Result<PathBuf, Error>;
    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error>;
}

impl IriExt for Iri {
    fn to_path_buf(&self) -> Result<PathBuf, Error> {
        let buf =
            IriBuf::new(self.as_str().to_string()).map_err(|e| Error::InvalidIri(e.to_string()))?;
        IriBufExt::to_path_buf(&buf)
    }

    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error> {
        let pb = self.to_path_buf()?;
        pb.try_into().map_err(|_| Error::InvalidComponent)
    }
}

impl IriExt for IriBuf {
    fn to_path_buf(&self) -> Result<PathBuf, Error> {
        IriBufExt::to_path_buf(self)
    }

    fn to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error> {
        let pb = IriBufExt::to_path_buf(self)?;
        pb.try_into().map_err(|_| Error::InvalidComponent)
    }
}

pub(crate) fn encode_portable_iri(
    path: &crate::path::absolute::AbsolutePath,
) -> Result<IriBuf, Error> {
    path.to_file_iri()
}

// [spec:pathos:def:iri.decode]
pub trait IriBufExt {
    fn to_path_buf(&self) -> Result<PathBuf, Error>;
}

// [spec:pathos:req:iri.decode.file-scheme]
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl IriBufExt for IriBuf {
    fn to_path_buf(&self) -> Result<PathBuf, Error> {
        Ok(resolve_file_iri(self)?.to_path_buf())
    }
}

// [spec:pathos:req:iri.decode.container-scheme]
#[cfg(any(target_os = "android", target_os = "ios"))]
impl IriBufExt for IriBuf {
    fn to_path_buf(&self) -> Result<PathBuf, Error> {
        match self.scheme().as_str() {
            "file" => Ok(resolve_file_iri(self)?.to_path_buf()),
            "container" => Ok(resolve_container_iri(container_path()?, self)?.to_path_buf()),
            unhandled => Err(Error::InvalidScheme(
                unhandled.to_string(),
                &["file", "container"],
            )),
        }
    }
}

// [spec:pathos:req:iri.decode.container-scheme]
#[cfg(target_os = "android")]
#[inline(always)]
fn container_path() -> Result<PathBuf, Error> {
    let p = crate::android::user::CONTAINER_PATH.get().ok_or_else(|| {
        Error::UnresolvableContainer("No path set for container; call `set_container_path`.".into())
    })?;
    Ok(p.to_path_buf())
}

// [spec:pathos:req:iri.decode.container-scheme]
#[cfg(target_os = "ios")]
#[inline(always)]
fn container_path() -> Result<PathBuf, Error> {
    Ok(crate::ios::user::home_dir()
        .map_err(|_| Error::UnresolvableContainer("Could not resolve home directory".into()))?
        .to_path_buf())
}

// [spec:pathos:def:iri.decode]
#[derive(Clone, Debug, thiserror::Error)]
pub enum Error {
    #[error("Could not convert path component to UTF-8 representation.")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),

    #[error("Path must not contain parent or current directory components (e.g. `.` or `..`)")]
    InvalidComponent,

    #[error("Unsupported prefix.")]
    UnsupportedPrefix,

    #[error("Relative paths cannot be converted into file:// IRIs.")]
    NotAbsolute,

    #[error("Failed to parse input as an IRI: {0}")]
    InvalidIri(String),

    #[error("IRI is empty")]
    EmptyIri,

    #[error("IRI does not have a supported scheme. Got: '{0}', Supported: {1:?}")]
    InvalidScheme(String, &'static [&'static str]),

    #[error("Could not resolve container to path: {0}")]
    UnresolvableContainer(String),
}

fn bytes_to_os_string(bytes: Vec<u8>) -> Result<OsString, Error> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes)
            .map(OsString::from)
            .map_err(Error::InvalidUtf8)
    }
}

// [spec:pathos:req:iri.decode.file-scheme]
// [spec:pathos:sem:iri.decode.platform-segments]
#[inline]
fn resolve_file_iri(iri: &IriBuf) -> Result<AbsolutePathBuf, Error> {
    if iri.scheme() != "file" {
        return Err(crate::iri::Error::InvalidScheme(
            iri.scheme().to_string(),
            &["file"],
        ));
    }

    if iri.path().first().is_some() {
        let mut segments = iri
            .path()
            .segments()
            .map(|segment| -> Result<OsString, Error> {
                let bytes: Cow<'_, [u8]> = percent_decode_str(segment.as_str()).into();
                bytes_to_os_string(bytes.into_owned())
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter();

        let mut start = OsString::new();
        if !cfg!(unix) {
            start.push(segments.next().ok_or(Error::NotAbsolute)?);
        }

        let sep = OsString::from(std::path::MAIN_SEPARATOR.to_string());

        let os_string = segments.fold(start, |mut acc: OsString, cur: OsString| {
            acc.push(&sep);
            acc.push(cur);
            acc
        });

        if !std::path::Path::new(&os_string).is_absolute() {
            return Err(crate::iri::Error::NotAbsolute);
        }

        Ok(crate::path::absolute::AbsolutePathBuf(os_string))
    } else {
        Err(crate::iri::Error::NotAbsolute)
    }
}

// [spec:pathos:req:iri.decode.container-scheme]
// [spec:pathos:sem:iri.decode.platform-segments]
#[inline]
#[cfg(any(target_os = "android", target_os = "ios"))]
fn resolve_container_iri(prefix: PathBuf, iri: &IriBuf) -> Result<AbsolutePathBuf, Error> {
    let segments = iri
        .path()
        .segments()
        .map(|segment| -> Result<OsString, Error> {
            let bytes: Cow<'_, [u8]> = percent_decode_str(segment.as_str()).into();
            bytes_to_os_string(bytes.into_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;

    let sep = OsString::from(std::path::MAIN_SEPARATOR.to_string());

    let os_string = segments.into_iter().fold(
        prefix.into_os_string(),
        |mut acc: OsString, cur: OsString| {
            acc.push(&sep);
            acc.push(cur);
            acc
        },
    );

    if !std::path::Path::new(&os_string).is_absolute() {
        return Err(Error::NotAbsolute);
    }

    Ok(AbsolutePathBuf(os_string))
}

#[cfg(test)]
mod tests {
    use crate::{iri::IriBufExt, path::absolute::AbsolutePathBufExt};
    use iref::IriBuf;
    use std::path::PathBuf;

    // [spec:pathos:req:iri.decode.file-scheme/test]
    // [spec:pathos:sem:iri.decode.platform-segments/test]
    #[test]
    #[cfg(unix)]
    fn file_iri() {
        let iri = IriBuf::new("file:///Library/Caches/Pahkat".to_string()).unwrap();
        let value = iri.to_path_buf().unwrap();
        assert_eq!(value, PathBuf::from("/Library/Caches/Pahkat"))
    }

    // [spec:pathos:req:iri.decode.file-scheme/test]
    // [spec:pathos:sem:iri.decode.platform-segments/test]
    #[test]
    #[cfg(windows)]
    fn file_iri() {
        let iri = IriBuf::new("file:///C:/ProgramData/Pahkat/cache".to_string()).unwrap();
        let value = iri.to_path_buf().unwrap();
        assert_eq!(value, PathBuf::from(r"C:\ProgramData\Pahkat\cache"))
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
        assert!(matches!(
            iri.to_path_buf(),
            Err(crate::iri::Error::InvalidScheme(s, &["file"])) if s == "https"
        ));
    }

    #[test]
    fn rejects_empty_file_path() {
        let iri = IriBuf::new("file:".to_string()).unwrap();
        assert!(matches!(
            IriBufExt::to_path_buf(&iri),
            Err(crate::iri::Error::NotAbsolute)
        ));
    }

    #[test]
    #[cfg(unix)]
    fn borrowed_iri_decodes_to_absolute_path() {
        use crate::iri::IriExt;
        let iri = iref::Iri::new("file:///tmp/pathos").unwrap();
        let abs = iri.to_absolute_path_buf().unwrap();
        assert_eq!(abs.to_path(), std::path::Path::new("/tmp/pathos"));
        assert_eq!(iri.to_path_buf().unwrap(), PathBuf::from("/tmp/pathos"));
    }
}
