# Portable Path Serde Integration

Optional `serde` serialization of absolute paths as portable `file:` / `container:` IRIs, gated behind the `serde` Cargo feature.

## PortablePath Type

> [spec:pathos:def:serde.portable-path]
> When `feature = "serde"` is enabled, the crate defines and exports `PortablePath` (a `#[repr(transparent)]` wrapper around `AbsolutePathBuf` implementing `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Deref<Target = AbsolutePath>`, `AsRef<Path>`, `AsRef<AbsolutePath>`, `From<AbsolutePathBuf>`, `From<PortablePath> for AbsolutePathBuf`, `From<PortablePath> for PathBuf`, and `TryFrom<PathBuf>`) implementing `serde::Serialize` and `serde::Deserialize`.

## Portable IRI Serialization Round-Trip

> [spec:pathos:req:serde.portable-path.roundtrip]
> `PortablePath::serialize` MUST convert the wrapped path via `AbsolutePath::to_iri()` (producing a `container:` IRI when inside the active Android or iOS container and a `file:` IRI otherwise) and serialize the IRI as a string, mapping encoding failures to a `serde::ser::Error`. `PortablePath::deserialize` MUST deserialize a string, parse it as an `iref::IriBuf`, and decode it via `IriExt::to_absolute_path_buf()`, rejecting malformed IRIs, unsupported schemes, and relative traversal segments with a `serde::de::Error`.
