# Absolute Paths and `file:` IRI Encoding

Absolute path wrapper types, component validation, platform separator constants, and `file:` IRI encoding defined in `src/path/mod.rs` and `src/path/absolute.rs`.

## Types, Traits, and Separator Constants

> [spec:pathos:def:path.absolute]
> The `path` module defines platform separator constants `PATH_SEP_STR` and `PATH_SEP_CHAR` (`"\\"` and `'\\'` on Windows; `"/"` and `'/'` on Unix) and the `path::absolute` submodule. `path::absolute` defines transparent wrappers `AbsolutePath(OsStr)` (dereferencing to `std::path::Path`) and `AbsolutePathBuf(OsString)` (dereferencing to `AbsolutePath`, exposing `to_file_iri`), the validation error enum `TryFromError` (`NotAbsolute`, `ContainsRelComponents`), and conversion extension traits `AbsolutePathExt` (for `std::path::Path`) and `AbsolutePathBufExt` (for `std::path::PathBuf`).

## Absolute and Relative Component Validation

> [spec:pathos:req:path.absolute.validation]
> `TryFrom<&Path> for &AbsolutePath`, `TryFrom<PathBuf> for AbsolutePathBuf`, `AbsolutePathExt::to_absolute_path`, and `AbsolutePathBufExt::to_absolute_path_buf` MUST reject any path where `Path::is_absolute()` is false with `TryFromError::NotAbsolute`. For absolute paths, they MUST reject any path whose `Path::components()` iterator yields `Component::CurDir` (`.`) or `Component::ParentDir` (`..`) with `TryFromError::ContainsRelComponents`. Paths passing both checks MUST be accepted and wrap the underlying `OsStr` or `OsString`.

## `file:` IRI Percent-Encoding

> [spec:pathos:req:path.absolute.file-iri-encoding]
> `AbsolutePathBuf::to_file_iri` MUST build a `file:` IRI by starting with the `"file:/"` prefix, mapping path components into segments joined by `"/"`, and parsing the result with `iref::IriBuf::new` (mapping parse failures to `iri::Error::InvalidIri`). Each `Component::Normal` segment and each `Prefix::Verbatim`, `Prefix::UNC`, or `Prefix::VerbatimUNC` component MUST be converted to raw platform bytes with `os_str_bytes::OsStrBytes::to_bytes` and percent-encoded with `percent_encoding::NON_ALPHANUMERIC`. Non-absolute inputs MUST return `iri::Error::NotAbsolute`, and `Component::CurDir` or `Component::ParentDir` components MUST return `iri::Error::InvalidComponent`.

## OS Prefix and Root-Directory Handling

> [spec:pathos:sem:path.absolute.prefix-and-root]
> During `file:` IRI construction, `Component::RootDir` emits an empty segment on Unix (producing a `file:///` prefix before normal segments) and is omitted on Windows. Windows `Component::Prefix` values map as follows: `Prefix::Disk` and `Prefix::VerbatimDisk` emit `/{drive}:` (yielding `file:///{drive}:/...`), `Prefix::UNC` and `Prefix::VerbatimUNC` emit `{server}/{share}` with both parts percent-encoded (yielding `file://{server}/{share}/...`), `Prefix::Verbatim` emits the percent-encoded verbatim segment, and `Prefix::DeviceNS` returns `iri::Error::UnsupportedPrefix`.
