#![deny(rust_2018_idioms)]

pub use iref;

#[allow(unused_macros)]
macro_rules! dir {
    (| $x:ident | $($input:tt)*) => {
        DIRS.as_ref()
            .map(|$x| $($input)*)
            .map_err(|e| e.clone())
    }
}

// [spec:pathos:req:core.contract.platform-reexports]
pub mod iri;
pub mod path;

// [spec:pathos:req:core.contract.platform-reexports]
#[cfg(any(target_os = "android", all(unix, feature = "android")))]
pub mod android;
#[cfg(any(target_os = "ios", all(target_vendor = "apple", feature = "ios")))]
pub mod ios;
#[cfg(any(target_os = "linux", feature = "linux"))]
pub mod linux;
#[cfg(target_vendor = "apple")]
pub mod macos;
#[cfg(windows)]
pub mod windows;
#[cfg(any(unix, feature = "xdg"))]
pub mod xdg;

// [spec:pathos:req:core.contract.platform-reexports]
#[cfg(target_os = "android")]
pub use android::system;
#[cfg(target_os = "ios")]
pub use ios::system;
#[cfg(target_os = "linux")]
pub use linux::system;
#[cfg(target_os = "macos")]
pub use macos::system;
#[cfg(windows)]
pub use windows::system;

// [spec:pathos:req:core.contract.platform-reexports]
#[cfg(target_os = "android")]
pub use android::user;
#[cfg(target_os = "ios")]
pub use ios::user;
#[cfg(target_os = "linux")]
pub use linux::user;
#[cfg(target_os = "macos")]
pub use macos::user;
#[cfg(windows)]
pub use windows::user;

use std::path::{Path, PathBuf};
use std::sync::Arc;

// [spec:pathos:def:core.contract]
#[derive(Clone, Debug, thiserror::Error)]
pub enum Error {
    #[error("No directory found for: {0}")]
    NotFound(&'static str),

    #[error("Directory resolution failed: {0}")]
    DirectoryResolutionFailed(&'static str),

    #[error("Failed to create directory for path: '{}'", .1.display())]
    CreateDirectoryFailed(#[source] Arc<std::io::Error>, PathBuf),

    #[error("Failed to convert path to IRI")]
    IriConversionFailed(#[from] crate::iri::Error),

    #[error("Path not absolute")]
    PathNotAbsolute(#[from] crate::path::absolute::TryFromError),
}

// [spec:pathos:def:core.contract]
pub trait AppDirs: Sized {
    fn new<P>(prefix: P) -> Result<Self, Error>
    where
        P: Into<PathBuf>;
    fn create(&self) -> Result<(), Error>;
    fn data_dir(&self) -> &Path;
    fn config_dir(&self) -> &Path;
    fn cache_dir(&self) -> &Path;
    fn log_dir(&self) -> &Path;
    fn temporary_dir(&self) -> &Path;
}

// [spec:pathos:def:core.contract]
pub trait UserDirs: Sized {
    fn new() -> Result<Self, Error>;
    fn home_dir(&self) -> &Path;
    fn data_dir(&self) -> &Path;
    fn cache_dir(&self) -> &Path;
}
