// [spec:pathos:def:path.absolute+1]
pub mod absolute;

// [spec:pathos:def:serde.portable-path]
#[cfg(feature = "serde")]
pub mod portable;

// [spec:pathos:def:path.absolute+1]
#[cfg(windows)]
pub const PATH_SEP_STR: &str = r"\";
#[cfg(windows)]
pub const PATH_SEP_CHAR: char = '\\';

// [spec:pathos:def:path.absolute+1]
#[cfg(unix)]
pub const PATH_SEP_STR: &str = "/";
#[cfg(unix)]
pub const PATH_SEP_CHAR: char = '/';
