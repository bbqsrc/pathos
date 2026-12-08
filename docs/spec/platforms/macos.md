# macOS Directories

> [spec:pathos:def:macos.dirs+1]
> The `macos` module provides macOS (and shared Apple-platform) user and system directory resolution backed by `objc2-foundation`'s `NSFileManager`, organized into `macos::user` and `macos::system`. It exposes `user::Dirs`, `user::AppDirs`, and `system::AppDirs` (each deriving `Debug`, `Clone`, `PartialEq`, and `Eq` with inherent methods), OS-specific base-directory free functions (`home_dir`, `application_support_dir`, `data_dir`, `preferences_dir`, `cache_dir`, `log_dir`, `services_dir`), pure application-directory free functions, and full 5-directory `iri` submodules in both `user` and `system`.

## NSFileManager Resolution Semantics

> [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache+1]
> Each macOS directory lookup obtains `NSFileManager::defaultManager()` via `objc2-foundation` and calls `URLForDirectory_inDomain_appropriateForURL_create_error(directory, domain, None, false)` freshly per call without creating directories on disk and without caching errors or paths in a process-global `DIRS` static. Foundation errors or missing URL paths map into `Result<AbsolutePathBuf, Error>` (`Error::NotFound`) rather than panicking via `.unwrap()`. On macOS, `home_dir` resolves `NSFileManager::homeDirectoryForCurrentUser()`; on iOS, `home_dir` reads `std::env::home_dir()` and returns `Error::NotFound("Home")` if unavailable instead of panicking. `macos::user::Dirs::new()` resolves `home_dir`, `data_dir` / `application_support_dir` (`NSApplicationSupportDirectory`), `cache_dir` (`NSCachesDirectory`), `log_dir` (`NSLibraryDirectory` + `"Logs"`), `preferences_dir` (`NSLibraryDirectory` + `"Preferences"`), and `services_dir` (`NSLibraryDirectory` + `"Services"`) under `NSUserDomainMask`.

## User Application Directories and IRIs

> [spec:pathos:req:macos.dirs.user-app-dirs+1]
> `macos::user::AppDirs::new(prefix)` MUST accept `P: AsRef<Path>`, resolve user base directories freshly via `macos::user::Dirs::new()` without creating directories on disk, and derive validated `AbsolutePathBuf` paths:
> - `data_dir`: `<application_support_dir>/<prefix>`
> - `config_dir`: `<application_support_dir>/<prefix>/config`
> - `cache_dir`: `<user_cache_dir>/<prefix>`
> - `temporary_dir`: `<user_cache_dir>/<prefix>/tmp`
> - `log_dir`: `<user_log_dir>/<prefix>`
>
> Directory creation MUST be opt-in via `create_all()` and per-directory `ensure_{data,config,cache,log,temporary}_dir()` (setting Unix `0o700` on `temporary_dir`). The `macos::user` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>`, delegate purely to `AppDirs::new(prefix)`, and return `Result<AbsolutePathBuf, Error>`. `macos::user::iri::app_{data,config,cache,log,temporary}_dir` MUST encode the corresponding pure paths via `AbsolutePath::to_iri()`.

## System Directories and IRIs

> [spec:pathos:req:macos.dirs.system-dirs+1]
> The `macos::system` base-directory free functions MUST resolve `NSLocalDomainMask` paths via `objc2-foundation` without panicking and return `Result<AbsolutePathBuf, Error>` for `services_dir` (`NSLibraryDirectory` + `"Services"`), `application_support_dir` and its alias `data_dir` (`NSApplicationSupportDirectory`), `cache_dir` (`NSCachesDirectory`), and `log_dir` (`NSLibraryDirectory` + `"Logs"`). Both `macos::system::AppDirs::new(prefix)` and the `macos::system` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>`, perform zero filesystem writes, and derive identical paths: `data_dir` as `<application_support_dir>/<prefix>`, `config_dir` as `<application_support_dir>/<prefix>/config`, `cache_dir` as `<system_cache_dir>/<prefix>`, `temporary_dir` as `<system_cache_dir>/<prefix>/tmp`, and `log_dir` as `<system_log_dir>/<prefix>`. `macos::system::iri` MUST expose all five pure `app_{data,config,cache,log,temporary}_dir` builders returning `Result<IriBuf, Error>`.
