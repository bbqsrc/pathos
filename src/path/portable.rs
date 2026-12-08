//! Serde wrapper serializing absolute paths as portable `file:` / `container:` IRIs.

use std::ops::Deref;
use std::path::{Path, PathBuf};

use iref::IriBuf;
use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::iri::IriExt;
use crate::path::absolute::{AbsolutePath, AbsolutePathBuf, TryFromError};

/// Transparent wrapper around [`AbsolutePathBuf`] that serializes via
/// [`AbsolutePath::to_iri`] and deserializes via [`IriExt::to_absolute_path_buf`].
///
/// ```
/// use std::path::PathBuf;
/// use pathos::PortablePath;
///
/// #[cfg(unix)]
/// {
///     let path = PortablePath::try_from(PathBuf::from("/tmp/my-app/config.toml"))?;
///     let json = serde_json::to_string(&path)?;
///     assert_eq!(json, "\"file:///tmp/my-app/config.toml\"");
///
///     let roundtrip: PortablePath = serde_json::from_str(&json)?;
///     assert_eq!(roundtrip, path);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
// [spec:pathos:def:serde.portable-path]
#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortablePath(AbsolutePathBuf);

impl PortablePath {
    /// Consumes the wrapper and returns the inner [`AbsolutePathBuf`].
    #[inline]
    pub fn into_inner(self) -> AbsolutePathBuf {
        self.0
    }
}

impl Deref for PortablePath {
    type Target = AbsolutePath;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<Path> for PortablePath {
    #[inline]
    fn as_ref(&self) -> &Path {
        self.0.as_ref()
    }
}

impl AsRef<AbsolutePath> for PortablePath {
    #[inline]
    fn as_ref(&self) -> &AbsolutePath {
        &self.0
    }
}

impl From<AbsolutePathBuf> for PortablePath {
    #[inline]
    fn from(path: AbsolutePathBuf) -> Self {
        Self(path)
    }
}

impl From<PortablePath> for AbsolutePathBuf {
    #[inline]
    fn from(path: PortablePath) -> Self {
        path.0
    }
}

impl From<PortablePath> for PathBuf {
    #[inline]
    fn from(path: PortablePath) -> Self {
        path.0.into()
    }
}

impl TryFrom<PathBuf> for PortablePath {
    type Error = TryFromError;

    #[inline]
    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        AbsolutePathBuf::try_from(path).map(Self)
    }
}

// [spec:pathos:def:serde.portable-path]
// [spec:pathos:req:serde.portable-path.roundtrip]
impl Serialize for PortablePath {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let iri = self.0.to_iri().map_err(S::Error::custom)?;
        serializer.serialize_str(iri.as_str())
    }
}

// [spec:pathos:def:serde.portable-path]
// [spec:pathos:req:serde.portable-path.roundtrip]
impl<'de> Deserialize<'de> for PortablePath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        let iri = IriBuf::new(raw).map_err(D::Error::custom)?;
        let path = iri.to_absolute_path_buf().map_err(D::Error::custom)?;
        Ok(Self(path))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    // [spec:pathos:def:serde.portable-path/test]
    // [spec:pathos:req:serde.portable-path.roundtrip/test]
    #[test]
    fn portable_path_traits_and_json_roundtrip() {
        #[cfg(unix)]
        let raw = PathBuf::from("/tmp/pathos/My App/config.toml");
        #[cfg(windows)]
        let raw = PathBuf::from(r"C:\Temp\My App\config.toml");

        let portable = PortablePath::try_from(raw.clone()).unwrap();
        assert_eq!(portable.as_ref() as &Path, raw.as_path());
        assert_eq!(portable.to_path(), raw.as_path());

        let cloned = portable.clone();
        assert_eq!(portable, cloned);
        assert!(portable <= cloned);

        let mut set = HashSet::new();
        set.insert(portable.clone());
        assert!(set.contains(&cloned));

        let json = serde_json::to_string(&portable).unwrap();
        #[cfg(unix)]
        assert_eq!(json, "\"file:///tmp/pathos/My%20App/config.toml\"");
        #[cfg(windows)]
        assert_eq!(json, "\"file:///C:/Temp/My%20App/config.toml\"");

        let decoded: PortablePath = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, portable);

        let abs: AbsolutePathBuf = decoded.into();
        let back = PortablePath::from(abs.clone());
        assert_eq!(back.into_inner(), abs);
        let path_buf: PathBuf = PortablePath::from(abs).into();
        assert_eq!(path_buf, raw);

        assert!(PortablePath::try_from(PathBuf::from("relative/path")).is_err());
    }

    // [spec:pathos:req:serde.portable-path.roundtrip/test]
    #[test]
    fn portable_path_decodes_legacy_and_rejects_bad_iris() {
        #[cfg(unix)]
        {
            let legacy: PortablePath =
                serde_json::from_str("\"file:///tmp/%2Econfig/my%2Dapp%5F1%2E0\"").unwrap();
            assert_eq!(legacy.to_path(), Path::new("/tmp/.config/my-app_1.0"));
        }

        assert!(serde_json::from_str::<PortablePath>("\"not a valid iri\"").is_err());
        assert!(serde_json::from_str::<PortablePath>("\"https://example.com/foo\"").is_err());
        assert!(serde_json::from_str::<PortablePath>("\"file:///tmp/%2E%2E/etc/passwd\"").is_err());
        assert!(serde_json::from_str::<PortablePath>("\"file:///tmp/../etc/passwd\"").is_err());
        assert!(serde_json::from_str::<PortablePath>("\"file:///tmp/bad%00name\"").is_err());
    }
}
