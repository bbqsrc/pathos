# Linux Directories

> [spec:pathos:def:linux.dirs]
> The `linux` module provides Linux user and system directory resolution organized into `linux::user` (backed by XDG base directories) and `linux::system` (backed by Filesystem Hierarchy Standard paths). It exposes `user::Dirs` implementing `UserDirs`, `user::AppDirs` and `system::AppDirs` implementing `AppDirs`, base and application directory free functions, and `linux::user::iri`.

## XDG-Backed User Directories and IRIs

> [spec:pathos:req:linux.dirs.user-xdg]
> `linux::user::Dirs::new()` MUST resolve `home_dir`, `data_dir`, and `cache_dir` via `xdg::home_dir()`, `xdg::data_home()`, and `xdg::cache_home()`, and `linux::user::{data_dir, cache_dir}` MUST return `&'static Path` references from a lazily initialized static `DIRS` instance, cloning any cached error. `linux::user::AppDirs::new(prefix)` MUST resolve XDG directories directly and derive:
> - `data_dir`: `<xdg::data_home>/<prefix>`
> - `config_dir`: `<xdg::config_home>/<prefix>`
> - `cache_dir`: `<xdg::cache_home>/<prefix>`
> - `temporary_dir`: `<cache_dir>/tmp`
> - `log_dir`: `<data_dir>/log`
>
> `linux::user::AppDirs::new(prefix)` MUST eagerly call `AppDirs::create()`, which MUST create all five directories via `std::fs::create_dir_all` and map any I/O failure to `Error::CreateDirectoryFailed` with the failing path. The `linux::user` free functions `app_data_dir`, `app_config_dir`, `app_log_dir`, `app_cache_dir`, and `app_temporary_dir` MUST delegate to `AppDirs::new(prefix)`. `linux::user::iri::app_cache_dir` and `linux::user::iri::app_temporary_dir` MUST delegate to `linux::user::app_cache_dir` and `linux::user::app_temporary_dir` respectively, validate the resulting path via `to_absolute_path_buf()`, and encode it via `to_file_iri()`.

## FHS System Directories

> [spec:pathos:req:linux.dirs.system-fhs]
> The `linux::system` free functions MUST return FHS `PathBuf` values directly without creating directories on disk:
> - `app_data_dir(prefix)`: `/usr/share/<prefix>`
> - `app_config_dir(prefix)`: `/etc/<prefix>`
> - `app_cache_dir(prefix)`: `/var/cache/<prefix>`
> - `app_temporary_dir(prefix)`: `/var/tmp/<prefix>`
> - `app_log_dir(prefix)`: `/var/log/<prefix>`
>
> `linux::system::AppDirs::new(prefix)` MUST derive `data_dir` as `/usr/share/<prefix>`, `config_dir` as `/usr/share/<prefix>/config`, `cache_dir` as `/var/cache/<prefix>`, `temporary_dir` as `/var/cache/<prefix>/tmp`, and `log_dir` as `/var/log/<prefix>` (rather than using `/etc/<prefix>` or `/var/tmp/<prefix>` for `config_dir` and `temporary_dir`), and MUST eagerly create all five directories via `std::fs::create_dir_all`, mapping I/O failures to `Error::CreateDirectoryFailed` with the failing path.
