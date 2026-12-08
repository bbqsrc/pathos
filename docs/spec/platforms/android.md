# Android Container Directories and C FFI

## Container Module and State

> [spec:pathos:def:android.container+1]
> The `pathos::android` module (compiled when `target_os = "android"` or `all(unix, feature = "android")`) exposes `android::user` and `android::system`. `android::user` holds the crate-internal write-once `CONTAINER_PATH: std::sync::OnceLock<AbsolutePathBuf>` and exposes `set_container_path`, `container_path`, the unmangled C ABI symbol `pathos_set_container_path(container_path: *const c_char) -> i32`, `Dirs`, `AppDirs` (both `Debug`, `Clone`, `PartialEq`, `Eq`), pure base and application directory free functions, and the full 5-directory `android::user::iri` submodule. `android::system` exposes uniform stubs (`AppDirs`, `app_{data,config,cache,log,temporary}_dir`, and `iri`) returning `Error::NotFound("Android system directories")` for cross-platform API parity.

## Container Initialization and C FFI Semantics

> [spec:pathos:sem:android.container.init-ffi+1]
> `CONTAINER_PATH` is backed by `std::sync::OnceLock<AbsolutePathBuf>`. Calling `set_container_path<P: AsRef<Path>>(path: P)` validates `path` as an `AbsolutePathBuf` (returning `Err(Error::PathNotAbsolute(..))` on invalid paths) and attempts to initialize `CONTAINER_PATH` once, returning `Ok(true)` if stored and `Ok(false)` (logging a warning rather than claiming the new path was set) if `CONTAINER_PATH` was already populated. The `#[no_mangle] pub unsafe extern "C" fn pathos_set_container_path(container_path: *const c_char) -> i32` checks `container_path.is_null()` first (logging an error and returning `-1`), decodes non-null C string bytes via `CStr::from_ptr` and `OsStr::from_bytes`, validates them as an `AbsolutePathBuf` (returning `-1` on invalid path), and returns `0` when newly set or `1` when already initialized.

## User Directory and IRI Helpers

> [spec:pathos:req:android.container.user-dirs+1]
> `android::user::container_path()`, `android::user::Dirs::new()`, `android::user::AppDirs::new(prefix)`, and all `android::user` path free functions MUST return `Err(Error::ContainerNotInitialized)` when `CONTAINER_PATH` is uninitialized rather than panicking. Using the standard Android sandbox layout without eager disk writes, `android::user::Dirs::new()` MUST return `home_dir` = `<container>`, `data_dir` = `<container>/files/data`, and `cache_dir` = `<container>/cache`; `android::user::AppDirs::new(prefix)` (accepting `P: AsRef<Path>`) MUST derive:
> - `data_dir`: `<container>/files/data/<prefix>`
> - `config_dir`: `<container>/files/config/<prefix>`
> - `log_dir`: `<container>/files/log/<prefix>`
> - `cache_dir`: `<container>/cache/<prefix>`
> - `temporary_dir`: `<container>/cache/<prefix>/tmp`
>
> Directory creation MUST be opt-in via `create_all()` and `ensure_*_dir()` (setting Unix `0o700` on `temporary_dir`). `android::user::iri::app_{data,config,log,cache,temporary}_dir<P: AsRef<Path>>` MUST reject absolute or `.`/`..` prefixes with `Error::PathNotAbsolute`, percent-encode each segment with the RFC 3986 path-segment set (never panicking on spaces or special characters), and construct open (trailing-slash) `container:` IRIs matching the sandbox layout (`container:/files/{data,config,log}/<prefix>/`, `container:/cache/<prefix>/`, and `container:/cache/<prefix>/tmp/`) without requiring `CONTAINER_PATH` to be initialized.
