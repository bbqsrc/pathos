# macOS Directories

> [spec:pathos:def:macos.dirs]
> The `macos` module provides macOS (and shared Apple-platform) user and system directory resolution backed by Foundation's `NSFileManager` default manager, organized into `macos::user` and `macos::system`. It exposes `user::Dirs` implementing `UserDirs`, `user::AppDirs` and `system::AppDirs` implementing `AppDirs`, base and application directory free functions, and `iri` submodules in both `user` and `system`.

## NSFileManager Resolution and Caching

> [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
> `macos::FILE_MANAGER` lazily initializes `NSFileManager::default_manager()` once per process. Each `static_path!` invocation resolves `FILE_MANAGER.url_for_directory(directory, domain, None, false)` on first use without creating the target directory (panicking if Foundation returns an error), optionally appends a single subdirectory component separated by `/`, and caches the resulting `Result<PathBuf, Error>` in a per-call-site `OnceCell` for the lifetime of the process. `macos::user::Dirs::new()` resolves `home_dir` via `NSFileManager::home_directory_for_current_user()` on macOS (or `std::env::home_dir()` on iOS) together with cached `NSUserDomainMask` paths for `data_dir` / `application_support_dir` (`NSApplicationSupportDirectory`), `cache_dir` (`NSCachesDirectory`), `log_dir` (`NSLibraryDirectory` + `"Logs"`), `preferences_dir` (`NSLibraryDirectory` + `"Preferences"`), and `services_dir` (`NSLibraryDirectory` + `"Services"`). The `macos::user` base-directory free functions (`home_dir`, `application_support_dir`, `data_dir` aliasing `application_support_dir`, `preferences_dir`, `cache_dir`, `log_dir`, and `services_dir`) return `&'static Path` references from a lazily initialized static `DIRS` instance, cloning any cached error.

## User Application Directories and IRIs

> [spec:pathos:req:macos.dirs.user-app-dirs]
> `macos::user::AppDirs::new(prefix)` MUST resolve user base directories via `macos::user::Dirs::new()` and derive:
> - `data_dir`: `<application_support_dir>/<prefix>`
> - `config_dir`: `<application_support_dir>/<prefix>/config`
> - `cache_dir`: `<user_cache_dir>/<prefix>`
> - `temporary_dir`: `<user_cache_dir>/<prefix>/tmp`
> - `log_dir`: `<user_log_dir>/<prefix>`
>
> `macos::user::AppDirs::new(prefix)` MUST eagerly call `AppDirs::create()`, which MUST create all five directories via `std::fs::create_dir_all` and map any I/O failure to `Error::CreateDirectoryFailed` with the failing path. The `macos::user` free functions `app_data_dir`, `app_config_dir`, `app_log_dir`, `app_cache_dir`, and `app_temporary_dir` MUST delegate to `AppDirs::new(prefix)`. `macos::user::iri::app_cache_dir` and `macos::user::iri::app_temporary_dir` MUST delegate to `macos::user::app_cache_dir` and `macos::user::app_temporary_dir` respectively, validate the resulting path via `to_absolute_path_buf()`, and encode it via `to_file_iri()`.

## System Directories and IRIs

> [spec:pathos:req:macos.dirs.system-dirs]
> The `macos::system` base-directory free functions MUST resolve `NSLocalDomainMask` paths via `static_path!` and return `&'static Path` for `services_dir` (`NSLibraryDirectory` + `"Services"`), `application_support_dir` and its alias `data_dir` (`NSApplicationSupportDirectory`), `cache_dir` (`NSCachesDirectory`), and `log_dir` (`NSLibraryDirectory` + `"Logs"`). `macos::system::AppDirs::new(prefix)` MUST derive `data_dir` as `<application_support_dir>/<prefix>`, `config_dir` as `<application_support_dir>/<prefix>/config`, `cache_dir` as `<system_cache_dir>/<prefix>`, `temporary_dir` as `<system_cache_dir>/<prefix>/tmp`, and `log_dir` as `<system_log_dir>/<prefix>`, and MUST eagerly create all five directories via `std::fs::create_dir_all`, mapping I/O failures to `Error::CreateDirectoryFailed`. By contrast, the `macos::system` application free functions MUST return `PathBuf` directly without creating directories on disk: `app_config_dir(prefix)` as `<application_support_dir>/<prefix>` (without a trailing `config` segment), `app_cache_dir(prefix)` as `<system_cache_dir>/<prefix>`, `app_temporary_dir(prefix)` as `<system_cache_dir>/<prefix>/tmp`, and `app_log_dir(prefix)` as `<system_log_dir>/<prefix>`. `macos::system::iri::app_cache_dir` and `macos::system::iri::app_temporary_dir` MUST convert the non-created paths from `macos::system::app_cache_dir` and `macos::system::app_temporary_dir` via `to_absolute_path_buf()` and `to_file_iri()`.
