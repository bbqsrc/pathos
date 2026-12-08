# XDG Base Directories and Unix Runtime Directory

XDG Base Directory Specification lookups and Unix `XDG_RUNTIME_DIR` validation defined in `src/xdg/mod.rs`.

## Base Directory Functions and Runtime Error Type

> [spec:pathos:def:xdg.base-dirs+1]
> The `xdg` module defines pure, uncached directory lookup functions `home_dir`, `data_home`, `config_home`, and `cache_home` (returning `Result<AbsolutePathBuf, Error>`) and `data_dirs` and `config_dirs` (returning `Vec<AbsolutePathBuf>`). On `unix` targets, it also defines `runtime_dir() -> Result<AbsolutePathBuf, RuntimeDirError>` and the `#[non_exhaustive]` `RuntimeDirError` enum (deriving `Debug`, `Clone`, and `thiserror::Error`) with variants `Undefined`, `NotADirectory`, `Metadata(Arc<std::io::Error>)`, `InvalidOwnership(u32, u32)` (displaying expected `{0}` and actual `{1}`), and `InvalidAccessMode(u32)`.

## Environment Variable Filtering and Fallbacks

> [spec:pathos:req:xdg.base-dirs.env-fallback+1]
> `home_dir` MUST resolve the user's home directory freshly via `std::env::home_dir()`, returning `Error::NotFound("Home")` when unavailable or invalid. `data_home`, `config_home`, and `cache_home` MUST read `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, and `XDG_CACHE_HOME` freshly on every call and return the value as an `AbsolutePathBuf` when it is valid; when the variable is unset, empty, or not a valid absolute path without relative components, they MUST fall back to `home_dir()` joined with `.local/share`, `.config`, and `.cache` respectively. `data_dirs` and `config_dirs` MUST read `XDG_DATA_DIRS` and `XDG_CONFIG_DIRS`, split values via `std::env::split_paths`, and retain only valid `AbsolutePathBuf` entries; whenever the variable is unset, empty, or yields zero valid absolute entries, they MUST fall back to `["/usr/local/share", "/usr/share"]` and `["/etc/xdg"]` respectively.

## Unix Runtime Directory Validation

> [spec:pathos:sem:xdg.base-dirs.runtime-dir+1]
> On `unix` targets, `runtime_dir` reads `XDG_RUNTIME_DIR` freshly and returns `RuntimeDirError::Undefined` when the variable is unset, empty, or not a valid `AbsolutePathBuf`. It inspects the path via `std::fs::metadata`, mapping filesystem errors through `Arc::new` into `RuntimeDirError::Metadata`, and returns `RuntimeDirError::NotADirectory` if `!meta.is_dir()`. It compares `meta.uid()` against `libc::getuid()` (returning `RuntimeDirError::InvalidOwnership(uid, meta.uid())` on mismatch) and compares the masked permission bits `meta.mode() & 0o777` against `0o700` (returning `RuntimeDirError::InvalidAccessMode(meta.mode() & 0o777)` on mismatch), returning `Ok(dir)` when all checks pass.
