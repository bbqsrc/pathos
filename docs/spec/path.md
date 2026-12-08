# Absolute Paths and `file:` IRI Encoding

Absolute path wrapper types, component validation, platform separator constants, and RFC 3986 `file:` IRI encoding defined in `src/path/mod.rs` and `src/path/absolute.rs`.

## Types, Traits, and Separator Constants

> [spec:pathos:def:path.absolute+1]
> The `path` module defines platform separator constants `PATH_SEP_STR` and `PATH_SEP_CHAR` (`"\\"` and `'\\'` on Windows; `"/"` and `'/'` on Unix) and the `path::absolute` submodule. `path::absolute` defines `#[non_exhaustive]` `TryFromError` (`NotAbsolute`, `ContainsRelComponents`, implementing `Debug`, `Clone`, `PartialEq`, `Eq`, `Display`, `Error`), transparent wrappers `AbsolutePath(OsStr)` (implementing `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Deref<Target = Path>`, `AsRef<Path>`, `AsRef<OsStr>`, `ToOwned<Owned = AbsolutePathBuf>`, `Display`, `to_path`, `to_path_buf`, `to_absolute_path_buf`, `join_relative`, `to_file_iri`, `to_iri`) and `AbsolutePathBuf(OsString)` (implementing `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Deref<Target = AbsolutePath>`, `AsRef<Path>`, `AsRef<OsStr>`, `AsRef<AbsolutePath>`, `Borrow<AbsolutePath>`, `Display`, `From<AbsolutePathBuf> for PathBuf`, `TryFrom<PathBuf>`, `into_path_buf`), and extension traits `AbsolutePathExt` (for `Path`) and `AbsolutePathBufExt` (for `PathBuf`).

## Absolute and Relative Component Validation

> [spec:pathos:req:path.absolute.validation+1]
> `TryFrom<&Path> for &AbsolutePath`, `TryFrom<PathBuf> for AbsolutePathBuf`, `AbsolutePathExt::to_absolute_path`, `AbsolutePathExt::to_absolute_path_buf`, `AbsolutePathBufExt::into_absolute_path_buf`, and `AbsolutePathBufExt::to_absolute_path_buf` MUST reject any path where `Path::is_absolute()` is false with `TryFromError::NotAbsolute`, and MUST reject any path whose `Path::components()` yields `Component::CurDir` (`.`) or `Component::ParentDir` (`..`) with `TryFromError::ContainsRelComponents`. `AbsolutePath::join_relative` MUST reject any argument containing `Component::Prefix`, `Component::RootDir`, `Component::CurDir`, or `Component::ParentDir` with `TryFromError::ContainsRelComponents` so joining cannot replace the root or traverse upward.

## `file:` IRI Percent-Encoding

> [spec:pathos:req:path.absolute.file-iri-encoding+1]
> `AbsolutePath::to_file_iri` MUST build a `file:` IRI starting with `"file:/"`, mapping path components into segments joined by `"/"`, and parsing the result with `iref::IriBuf::new` (mapping parse failures to `iri::Error::InvalidIri`). Each `Component::Normal` segment and each `Prefix::Verbatim`, `Prefix::UNC`, or `Prefix::VerbatimUNC` component MUST obtain raw bytes via `std::ffi::OsStr::as_encoded_bytes` and percent-encode with an RFC 3986 path-segment `AsciiSet` that preserves unreserved ASCII characters (`A-Za-z0-9-._~`) while percent-encoding controls, spaces, `%`, `/`, `\`, `?`, `#`, `[`, `]`, and other reserved or non-ASCII bytes. Non-absolute inputs MUST return `iri::Error::NotAbsolute`, and `Component::CurDir` or `Component::ParentDir` components MUST return `iri::Error::InvalidComponent`.

## OS Prefix and Root-Directory Handling

> [spec:pathos:sem:path.absolute.prefix-and-root+1]
> During `file:` IRI construction, `Component::RootDir` emits an empty segment on Unix (producing a `file:///` prefix before normal segments) and is omitted on Windows. Windows `Component::Prefix` values map as follows: `Prefix::Disk(d)` and `Prefix::VerbatimDisk(d)` emit `/{d}:` using safe `d as char` conversion (yielding `file:///{d}:/...`), `Prefix::UNC(server, share)` and `Prefix::VerbatimUNC(server, share)` emit `{server}/{share}` with both parts percent-encoded (yielding `file://{server}/{share}/...`), `Prefix::Verbatim` emits the percent-encoded verbatim segment, and `Prefix::DeviceNS` returns `iri::Error::UnsupportedPrefix`.
