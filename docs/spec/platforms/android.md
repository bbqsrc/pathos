# Android Container Directories and C FFI

## Container Module and State

> [spec:pathos:def:android.container]
> The `pathos::android` module (compiled when `target_os = "android"` or the `android` feature is enabled) exposes `android::user` and an empty `android::system` submodule. `android::user` holds the crate-internal write-once global `CONTAINER_PATH: once_cell::sync::OnceCell<PathBuf>` and exposes `set_container_path(path: PathBuf)`, the unmangled C ABI symbol `pathos_set_container_path(container_path: *const c_char)`, the directory helpers `app_cache_dir` and `app_temporary_dir`, and the `android::user::iri` submodule containing `app_cache_dir` and `app_temporary_dir`.

## Container Initialization and C FFI Semantics

> [spec:pathos:sem:android.container.init-ffi]
> `CONTAINER_PATH` is initialized at most once via `OnceCell::set`. Calling `set_container_path` attempts to store `path` in `CONTAINER_PATH`, ignores any `Err` returned when `CONTAINER_PATH` is already populated, and logs the passed path via `log::info!`. The `#[no_mangle] unsafe extern "C"` function `pathos_set_container_path` checks `container_path.is_null()` first; on a null pointer, it logs an error via `log::error!` and returns immediately without modifying `CONTAINER_PATH`. On a non-null NUL-terminated C string pointer, it decodes raw bytes through `CStr::from_ptr` and Unix `OsStr::from_bytes` into a `PathBuf`, attempts the same write-once `CONTAINER_PATH.set` call (ignoring an already-set error), and logs the decoded path via `log::info!`.

## User Directory and IRI Helpers

> [spec:pathos:req:android.container.user-dirs]
> `android::user::app_cache_dir(prefix)` MUST read `CONTAINER_PATH`, panic with `"no path set for container; call set_container_path."` if `CONTAINER_PATH` is uninitialized, and return `<CONTAINER_PATH>/cache/<prefix>`. `android::user::app_temporary_dir(prefix)` MUST return `std::env::temp_dir().join(prefix)` without consulting `CONTAINER_PATH`. `android::user::iri::app_cache_dir(prefix)` MUST construct an open (trailing-slash) `container:` IRI rooted at `container:/cache/` by splitting `prefix` on `'/'` and pushing each segment onto the IRI path (panicking if segment conversion fails) without reading `CONTAINER_PATH`. `android::user::iri::app_temporary_dir(prefix)` MUST convert `android::user::app_temporary_dir(prefix)` into an `AbsolutePathBuf` and encode it as a `file:` IRI via `AbsolutePathBufExt::to_file_iri`, propagating any `Error`.
