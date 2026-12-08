# Linux Directories

> [spec:pathos:def:linux.dirs+1]
> The `linux` module provides Linux (and non-Linux Unix / BSD fallback) user and system directory resolution organized into `linux::user` (backed by XDG base directories) and `linux::system` (backed by Filesystem Hierarchy Standard paths). It exposes `user::Dirs`, `user::AppDirs`, and `system::AppDirs` (each deriving `Debug`, `Clone`, `PartialEq`, and `Eq` with inherent methods), base-directory free functions including `user::home_dir`, `user::data_dir`, and `user::cache_dir`, pure application-directory free functions, and full 5-directory `iri` submodules in both `linux::user` and `linux::system`.

## XDG-Backed User Directories and IRIs

> [spec:pathos:req:linux.dirs.user-xdg+1]
> `linux::user::Dirs::new()` and the base free functions `linux::user::{home_dir, data_dir, cache_dir}` MUST resolve `xdg::home_dir()`, `xdg::data_home()`, and `xdg::cache_home()` freshly per call without a process-global `DIRS` cache, returning `Result<AbsolutePathBuf, Error>`. `linux::user::AppDirs::new(prefix)` MUST accept `P: AsRef<Path>`, resolve XDG directories freshly without creating directories on disk, and derive validated `AbsolutePathBuf` paths:
> - `data_dir`: `<xdg::data_home>/<prefix>`
> - `config_dir`: `<xdg::config_home>/<prefix>`
> - `cache_dir`: `<xdg::cache_home>/<prefix>`
> - `temporary_dir`: `<xdg::cache_home>/<prefix>/tmp`
> - `log_dir`: `<xdg::data_home>/<prefix>/log`
>
> Directory creation MUST be opt-in via `create_all()` and `ensure_{data,config,cache,log,temporary}_dir()` (setting Unix `0o700` on `temporary_dir`). The `linux::user` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>` and delegate purely to `AppDirs::new(prefix)`. `linux::user::iri` MUST expose all five pure `app_{data,config,cache,log,temporary}_dir` builders encoding via `AbsolutePath::to_iri()`.

## FHS System Directories and IRIs

> [spec:pathos:req:linux.dirs.system-fhs+1]
> Both `linux::system::AppDirs::new(prefix)` and the `linux::system` free functions `app_{data,config,cache,log,temporary}_dir` MUST accept `P: AsRef<Path>`, perform zero filesystem writes, and derive identical FHS `AbsolutePathBuf` values:
> - `data_dir` / `app_data_dir`: `/usr/share/<prefix>`
> - `config_dir` / `app_config_dir`: `/etc/<prefix>`
> - `cache_dir` / `app_cache_dir`: `/var/cache/<prefix>`
> - `temporary_dir` / `app_temporary_dir`: `/var/tmp/<prefix>`
> - `log_dir` / `app_log_dir`: `/var/log/<prefix>`
>
> Directory creation on `linux::system::AppDirs` MUST be opt-in via `create_all()` and `ensure_*_dir()`. `linux::system::iri` MUST expose all five pure `app_{data,config,cache,log,temporary}_dir` builders returning `Result<IriBuf, Error>`.
