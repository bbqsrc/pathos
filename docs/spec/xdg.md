# XDG Base Directories and Unix Runtime Directory

XDG Base Directory Specification lookups and Unix `XDG_RUNTIME_DIR` validation defined in `src/xdg/mod.rs`.

## Base Directory Functions and Runtime Error Type

> [spec:pathos:def:xdg.base-dirs]
> The `xdg` module defines directory lookup functions `home_dir`, `data_home`, `config_home`, `cache_home`, `data_dirs`, and `config_dirs`. On `unix` targets, it also defines `runtime_dir() -> Result<PathBuf, RuntimeDirError>` and the `RuntimeDirError` enum (deriving `Debug`, `Clone`, and `thiserror::Error`) with variants `Undefined`, `Metadata(eieio::Error)`, `InvalidOwnership(u32, u32)`, and `InvalidAccessMode(u32)`.

## Environment Variable Filtering and Fallbacks

> [spec:pathos:req:xdg.base-dirs.env-fallback]
> `home_dir` MUST resolve the user's home directory via `std::env::home_dir()`, returning `Error::NotFound("Home")` when unavailable. `data_home`, `config_home`, and `cache_home` MUST read `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, and `XDG_CACHE_HOME` respectively and return the path if it is absolute; when the variable is unset or non-absolute, they MUST fall back to `home_dir()` joined with `.local/share`, `.config`, and `.cache` respectively. `data_dirs` and `config_dirs` MUST read `XDG_DATA_DIRS` and `XDG_CONFIG_DIRS` respectively: when set, they MUST split the value with `std::env::split_paths` and retain only absolute paths (yielding an empty `Vec` if no entry is absolute); when unset, they MUST return `["/usr/local/share/", "/usr/share/"]` and `["/etc/xdg/"]` respectively.

## Unix Runtime Directory Validation

> [spec:pathos:sem:xdg.base-dirs.runtime-dir]
> On `unix` targets, `runtime_dir` reads `XDG_RUNTIME_DIR` and returns `RuntimeDirError::Undefined` when the variable is unset or its value is not an absolute path. It inspects the directory via `std::fs::metadata`, mapping filesystem errors through `eieio::Error` into `RuntimeDirError::Metadata`. It then checks ownership by comparing `meta.uid()` against `libc::getuid()` (returning `RuntimeDirError::InvalidOwnership(uid, meta.uid())` on mismatch) and checks the access mode by comparing the raw `meta.mode()` value directly against `0o700` without masking file-type bits (returning `RuntimeDirError::InvalidAccessMode(meta.mode())` on mismatch), returning `Ok(dir)` only when both checks pass.
