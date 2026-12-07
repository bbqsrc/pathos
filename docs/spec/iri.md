# IRI Decoding and Container Scheme Resolution

Decoding `file:` and platform `container:` IRIs into filesystem paths, defined in `src/iri/mod.rs`.

## Decoding Trait and Error Type

> [spec:pathos:def:iri.decode]
> The `iri` module defines the `IriBufExt` trait (`to_path_buf(&self) -> Result<PathBuf, Error>`) implemented for `iref::IriBuf`, and the `iri::Error` enum (deriving `Clone`, `Debug`, and `thiserror::Error`) with variants `InvalidUtf8(std::string::FromUtf8Error)`, `InvalidComponent`, `UnsupportedPrefix`, `NotAbsolute`, `InvalidIri(iref::Error)`, `EmptyIri`, `InvalidScheme(String, &'static [&'static str])`, and `UnresolvableContainer(String)`.

## `file:` Scheme Decoding

> [spec:pathos:req:iri.decode.file-scheme]
> `IriBufExt::to_path_buf` MUST accept `file` scheme IRIs on all platforms, percent-decoding each IRI path segment with `percent_encoding::percent_decode_str` and converting the decoded bytes via `os_str_bytes::OsStringBytes::from_bytes`. On targets other than `android` and `ios`, any scheme other than `"file"` MUST return `Error::InvalidScheme(scheme, &["file"])`. A `file` IRI whose path has no segments (`iri.path().first().is_none()`) or whose assembled path fails `Path::is_absolute()` MUST return `Error::NotAbsolute`.

## `container:` Scheme Decoding on Android and iOS

> [spec:pathos:req:iri.decode.container-scheme]
> On `target_os = "android"` and `target_os = "ios"`, `IriBufExt::to_path_buf` MUST accept `"file"` and `"container"` schemes and MUST reject any other scheme with `Error::InvalidScheme(scheme, &["file", "container"])`. For `"container"` IRIs, the base container directory MUST be resolved from `android::user::CONTAINER_PATH` on Android or `ios::user::home_dir()` on iOS, returning `Error::UnresolvableContainer` if unavailable; each percent-decoded IRI path segment MUST then be appended onto that prefix separated by `std::path::MAIN_SEPARATOR`, returning `Error::NotAbsolute` if the assembled path fails `Path::is_absolute()`.

## Platform Segment Assembly and Invariant Semantics

> [spec:pathos:sem:iri.decode.platform-segments]
> When decoding a `file:` IRI on Unix, `resolve_file_iri` starts from an empty `OsString` and prefixes every decoded segment with `std::path::MAIN_SEPARATOR` (producing a leading `/`); on non-Unix targets (including Windows), the first decoded segment is pushed without a leading separator and subsequent segments are joined with `std::path::MAIN_SEPARATOR` (e.g., `file:///C:/...` decodes to `C:\...`). Both `resolve_file_iri` and `resolve_container_iri` panic via `OsString::from_bytes(...).expect(...)` if decoded bytes violate platform `OsString` invariants, and both construct `AbsolutePathBuf` directly without invoking `TryFrom` checks for `.` or `..` components.
