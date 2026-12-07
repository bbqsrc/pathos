# Windows Directories

> [spec:pathos:def:windows.dirs]
> The `windows` module provides Windows user and system directory resolution backed by Windows Known Folder queries (`windirs::known_folder_path`) cached through the `windows_path!` macro, organized into `windows::user` and `windows::system`. It exposes `user::Dirs` implementing `UserDirs`, `user::AppDirs` and `system::AppDirs` implementing `AppDirs`, base and application directory free functions, and `iri` submodules in both `user` and `system`.

## Known Folder Caching and User AppData Layout

> [spec:pathos:sem:windows.dirs.known-folder-user-layout]
> Each `windows_path!(folder_id)` call site queries `windirs::known_folder_path(folder_id)` on first use and caches `Some(path)` on success or `None` on failure in a per-call-site `OnceCell<Option<PathBuf>>` for the lifetime of the process. `windows::user::home_dir()` queries `windirs::FolderId::Profile` through `windows_path!` and yields `Error::NotFound("Home")` when unavailable. `windows::user::Dirs::new()` derives `roaming_dir` (`UserDirs::data_dir`) as `<Profile>/AppData/Roaming` and `local_dir` (`UserDirs::cache_dir`) as `<Profile>/AppData/Local` relative to the profile directory rather than querying separate AppData Known Folders. The `windows::user` base-directory free functions `data_dir` (aliased by `roaming_dir`) and `cache_dir` (aliased by `local_dir`) return `&'static Path` references from a lazily initialized static `DIRS` instance, cloning any cached error.

## User Application Directories and IRIs

> [spec:pathos:req:windows.dirs.user-app-dirs]
> `windows::user::AppDirs::new(prefix)` MUST resolve user base directories via `windows::user::Dirs::new()` and derive:
> - `data_dir`: `<Profile>/AppData/Roaming/<prefix>`
> - `config_dir`: `<data_dir>/config`
> - `log_dir`: `<data_dir>/log`
> - `cache_dir`: `<Profile>/AppData/Local/<prefix>/cache`
> - `temporary_dir`: `<cache_dir>/tmp`
>
> `windows::user::AppDirs::new(prefix)` MUST eagerly call `AppDirs::create()`, which MUST create all five directories via `std::fs::create_dir_all` and map any I/O failure to `Error::CreateDirectoryFailed` with the failing path. The `windows::user` free functions `app_data_dir`, `app_config_dir`, `app_log_dir`, `app_cache_dir`, and `app_temporary_dir` MUST delegate to `AppDirs::new(prefix)`. `windows::user::iri::app_cache_dir` and `windows::user::iri::app_temporary_dir` MUST delegate to `windows::user::app_cache_dir` and `windows::user::app_temporary_dir` respectively, validate the resulting path via `to_absolute_path_buf()`, and encode it via `to_file_iri()`.

## ProgramData System Directories and IRIs

> [spec:pathos:req:windows.dirs.system-dirs]
> `windows::system` MUST resolve the system base directory via `windows_path!(windirs::FolderId::ProgramData)` and return `Error::NotFound("ProgramData")` when unavailable. Both `windows::system::AppDirs::new(prefix)` and the `windows::system` free functions MUST derive the same five paths under `<ProgramData>`:
> - `data_dir` / `app_data_dir`: `<ProgramData>/<prefix>`
> - `config_dir` / `app_config_dir`: `<ProgramData>/<prefix>/config`
> - `cache_dir` / `app_cache_dir`: `<ProgramData>/<prefix>/cache`
> - `log_dir` / `app_log_dir`: `<ProgramData>/<prefix>/log`
> - `temporary_dir` / `app_temporary_dir`: `<ProgramData>/<prefix>/cache/tmp`
>
> `windows::system::AppDirs::new(prefix)` MUST eagerly create all five directories via `std::fs::create_dir_all` and map I/O failures to `Error::CreateDirectoryFailed`, whereas `windows::system::{app_data_dir, app_config_dir, app_cache_dir, app_log_dir, app_temporary_dir}` MUST NOT create directories on disk. `windows::system::iri::app_cache_dir` and `windows::system::iri::app_temporary_dir` MUST convert the non-created paths from `windows::system::app_cache_dir` and `windows::system::app_temporary_dir` via `to_absolute_path_buf()` and `to_file_iri()`.
