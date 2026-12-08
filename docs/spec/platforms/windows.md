# Windows Directories

> [spec:pathos:def:windows.dirs+1]
> The `windows` module provides Windows user and system directory resolution backed by Windows Known Folder queries (`windirs::known_folder_path`), organized into `windows::user` and `windows::system`. It exposes `user::Dirs`, `user::AppDirs`, and `system::AppDirs` (each deriving `Debug`, `Clone`, `PartialEq`, and `Eq` with inherent methods), base-directory free functions including public `user::home_dir`, `roaming_dir`, `local_dir`, `data_dir`, and `cache_dir`, pure application-directory free functions, and full 5-directory `iri` submodules in both `user` and `system`.

## Known Folder Resolution and User AppData Layout

> [spec:pathos:sem:windows.dirs.known-folder-user-layout+1]
> Each Windows base-directory lookup queries `windirs::known_folder_path(folder_id)` freshly per call without caching in a process-global `OnceCell` or `DIRS` static. `windows::user::home_dir()` queries `windirs::FolderId::Profile` (returning `Error::NotFound("Home")` when unavailable). `windows::user::Dirs::new()` queries `windirs::FolderId::Profile` for `home_dir`, `windirs::FolderId::RoamingAppData` for `roaming_dir` (`data_dir`), and `windirs::FolderId::LocalAppData` for `local_dir` (`cache_dir`), honoring redirected Windows AppData folders rather than hardcoding `<Profile>\AppData\{Roaming,Local}`. The `windows::user` base-directory free functions (`home_dir`, `roaming_dir`, `data_dir`, `local_dir`, `cache_dir`) return `Result<AbsolutePathBuf, Error>` freshly per call.

## User Application Directories and IRIs

> [spec:pathos:req:windows.dirs.user-app-dirs+1]
> `windows::user::AppDirs::new(prefix)` MUST accept `P: AsRef<Path>`, resolve user base directories freshly via `windows::user::Dirs::new()` without creating directories on disk, and derive validated `AbsolutePathBuf` paths:
> - `data_dir`: `<RoamingAppData>\<prefix>`
> - `config_dir`: `<RoamingAppData>\<prefix>\config`
> - `log_dir`: `<RoamingAppData>\<prefix>\log`
> - `cache_dir`: `<LocalAppData>\<prefix>\cache`
> - `temporary_dir`: `<LocalAppData>\<prefix>\cache\tmp`
>
> Directory creation MUST be opt-in via `create_all()` and per-directory `ensure_{data,config,cache,log,temporary}_dir()`. The `windows::user` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>`, delegate purely to `AppDirs::new(prefix)`, and return `Result<AbsolutePathBuf, Error>`. `windows::user::iri::app_{data,config,cache,log,temporary}_dir` MUST encode the corresponding pure paths via `AbsolutePath::to_iri()`.

## ProgramData System Directories and IRIs

> [spec:pathos:req:windows.dirs.system-dirs+1]
> `windows::system` MUST resolve the system base directory freshly via `windirs::known_folder_path(windirs::FolderId::ProgramData)` and return `Error::NotFound("ProgramData")` when unavailable. Both `windows::system::AppDirs::new(prefix)` and the `windows::system` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>`, perform zero filesystem writes, and derive identical paths under `<ProgramData>`:
> - `data_dir` / `app_data_dir`: `<ProgramData>\<prefix>`
> - `config_dir` / `app_config_dir`: `<ProgramData>\<prefix>\config`
> - `cache_dir` / `app_cache_dir`: `<ProgramData>\<prefix>\cache`
> - `log_dir` / `app_log_dir`: `<ProgramData>\<prefix>\log`
> - `temporary_dir` / `app_temporary_dir`: `<ProgramData>\<prefix>\cache\tmp`
>
> Directory creation on `windows::system::AppDirs` MUST be opt-in via `create_all()` and `ensure_*_dir()`. `windows::system::iri` MUST expose all five pure `app_{data,config,cache,log,temporary}_dir` builders returning `Result<IriBuf, Error>`.
