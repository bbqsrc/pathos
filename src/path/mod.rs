//! Strongly typed absolute path primitives and portable serialization wrappers.

// [spec:pathos:def:path.absolute+1]
pub mod absolute;

// [spec:pathos:def:serde.portable-path]
#[cfg(feature = "serde")]
pub mod portable;

/// Platform native path separator string (`\` on Windows, `/` on Unix).
// [spec:pathos:def:path.absolute+1]
#[cfg(windows)]
pub const PATH_SEP_STR: &str = r"\";
/// Platform native path separator character (`\` on Windows, `/` on Unix).
#[cfg(windows)]
pub const PATH_SEP_CHAR: char = '\\';

/// Platform native path separator string (`/` on Unix, `\` on Windows).
// [spec:pathos:def:path.absolute+1]
#[cfg(unix)]
pub const PATH_SEP_STR: &str = "/";
/// Platform native path separator character (`/` on Unix, `\` on Windows).
#[cfg(unix)]
pub const PATH_SEP_CHAR: char = '/';
