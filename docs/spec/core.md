# Core Contract

Core traits, unified error type, and platform module re-exports defined in `src/lib.rs`.

## Public API Surface

> [spec:pathos:def:core.contract]
> The crate root defines the unified `Error` enum (deriving `Clone`, `Debug`, and `thiserror::Error`) with variants `NotFound(&'static str)`, `DirectoryResolutionFailed(&'static str)`, `CreateDirectoryFailed(eieio::Error, PathBuf)`, `IriConversionFailed(crate::iri::Error)` (via `From`), and `PathNotAbsolute(crate::path::absolute::TryFromError)` (via `From`). It also defines two `Sized` traits for directory providers: `AppDirs` (`new`, `create`, `data_dir`, `config_dir`, `cache_dir`, `log_dir`, `temporary_dir`) and `UserDirs` (`new`, `home_dir`, `data_dir`, `cache_dir`).

## Platform Module Gating and Re-exports

> [spec:pathos:req:core.contract.platform-reexports]
> The crate root MUST unconditionally expose the `iri` and `path` modules. Platform modules MUST be conditionally compiled and exposed as follows: `android`, `ios`, `linux`, and `windows` when their corresponding `target_os` or Cargo feature is enabled; `macos` when `feature = "macos"`, `target_os = "macos"`, or `target_os = "ios"` is active; and `xdg` on `unix` targets or when `feature = "xdg"` is enabled. On `android`, `ios`, `linux`, `macos`, and `windows` targets, the crate root MUST re-export the active platform module's `system` and `user` submodules at `pathos::system` and `pathos::user`.
