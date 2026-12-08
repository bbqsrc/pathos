# IRI Decoding and Portable Container Scheme

Decoding `file:` and platform `container:` IRIs into validated absolute paths and encoding portable IRIs, defined in `src/iri/mod.rs`.

## Decoding Trait and Error Type

> [spec:pathos:def:iri.decode+1]
> The `iri` module defines `IriExt` (`to_path_buf(&self) -> Result<PathBuf, Error>` and `to_absolute_path_buf(&self) -> Result<AbsolutePathBuf, Error>`) implemented for `iref::Iri` and `iref::IriBuf` (with `IriBufExt` preserved as a compatibility trait for `iref::IriBuf`), and the `#[non_exhaustive]` `iri::Error` enum (deriving `Clone`, `Debug`, `PartialEq`, `Eq`, and `thiserror::Error`) with variants `InvalidEncoding`, `InvalidComponent`, `UnsupportedPrefix`, `NotAbsolute`, `InvalidIri(String)`, `InvalidScheme(String, &'static [&'static str])`, and `UnresolvableContainer(String)`.

## `file:` Scheme Decoding

> [spec:pathos:req:iri.decode.file-scheme+1]
> `IriExt::to_absolute_path_buf` and `IriExt::to_path_buf` MUST accept `file` scheme IRIs on all platforms, percent-decoding each IRI path segment with `percent_encoding::percent_decode_str` (preserving backward-compatible decoding of legacy `%2D`/`%2E`/`%5F`-encoded IRIs as well as RFC 3986 unreserved characters). On targets other than `android` and `ios`, any scheme other than `"file"` MUST return `Error::InvalidScheme(scheme, &["file"])`. Decoding MUST reject `.` or `..` path segments with `Error::InvalidComponent`, MUST return `Error::InvalidEncoding` instead of panicking if decoded bytes violate platform `OsString` encoding invariants, and MUST return `Error::NotAbsolute` if no valid absolute path is produced. On Windows (and in the UNC helper), a `file:` IRI carrying a non-empty authority host (other than `"localhost"`) MUST decode its host and path segments into a UNC path `\\{host}\{share}\...`.

## `container:` Scheme Decoding and Portable `to_iri()` Encoding

> [spec:pathos:req:iri.decode.container-scheme+1]
> On `target_os = "android"` and `target_os = "ios"`, `IriExt::to_absolute_path_buf` MUST accept `"file"` and `"container"` schemes and MUST reject any other scheme with `Error::InvalidScheme(scheme, &["file", "container"])`. For `"container"` IRIs, the base container directory MUST be resolved from `android::user::container_path()` on Android or `ios::user::home_dir()` on iOS, returning `Error::UnresolvableContainer` if unavailable; each percent-decoded IRI path segment MUST reject `.` and `..` with `Error::InvalidComponent` (preventing container escape) before appending onto the container root. `AbsolutePath::to_iri(&self)` MUST emit a `container:/...` IRI (with RFC 3986 percent-encoded segments relative to the container root) whenever the path lies inside the active Android or iOS container, and MUST emit `to_file_iri()` otherwise (and always on desktop targets).

## Platform Segment Assembly and Invariant Semantics

> [spec:pathos:sem:iri.decode.platform-segments+1]
> When decoding a `file:` IRI on Unix, `resolve_file_iri` starts from an empty `OsString` and prefixes every decoded segment with `std::path::MAIN_SEPARATOR` (producing a leading `/`); on Windows without a UNC authority host, the first decoded drive segment is pushed without a leading separator and subsequent segments are joined with `\` (e.g., `file:///C:/...` decodes to `C:\...`); on Windows with a non-empty non-localhost authority host, `\\` + decoded host is prefixed before `\`-joined path segments. Both `resolve_file_iri` and `resolve_container_iri` validate the assembled path through `TryFrom<PathBuf> for AbsolutePathBuf` without panicking.
