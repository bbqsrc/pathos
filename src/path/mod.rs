// [spec:pathos:def:path.absolute]
pub mod absolute;

// [spec:pathos:def:path.absolute]
#[cfg(windows)]
pub const PATH_SEP_STR: &str = r"\";
#[cfg(windows)]
pub const PATH_SEP_CHAR: char = '\\';

// [spec:pathos:def:path.absolute]
#[cfg(unix)]
pub const PATH_SEP_STR: &str = "/";
#[cfg(unix)]
pub const PATH_SEP_CHAR: char = '/';
