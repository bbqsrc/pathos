# iOS Directory Re-exports and Container IRIs

## Module Structure and Re-export Surface

> [spec:pathos:def:ios.container]
> The `pathos::ios` module (compiled when `target_os = "ios"` or the `ios` feature is enabled) exposes `ios::system` and `ios::user`. `ios::system` re-exports all public items from `crate::macos::system`. `ios::user` glob-re-exports all public items from `crate::macos::user` and defines its own `ios::user::iri` submodule containing `home_dir`, `app_config_dir`, `app_cache_dir`, `app_log_dir`, and `app_temporary_dir`.

## Re-export Delegation and Shadowed Container IRI Builders

> [spec:pathos:req:ios.container.iri-builders]
> `ios::system` MUST delegate its entire public surface to `crate::macos::system::*`, and `ios::user` MUST delegate its public surface to `crate::macos::user::*` except for `iri`, which `ios::user::iri` MUST shadow with `container:`-scheme IRI builders. `ios::user::iri::home_dir()` MUST return `IriBuf` for `"container:/"`. `ios::user::iri::app_config_dir(prefix)`, `app_cache_dir(prefix)`, and `app_log_dir(prefix)` MUST construct open (trailing-slash) `container:` IRIs under `container:/Library/Preferences/`, `container:/Library/Caches/`, and `container:/Library/Logs/` respectively by splitting the category and `prefix` on `'/'` and pushing each segment onto the IRI path (panicking if segment conversion fails). `ios::user::iri::app_temporary_dir(prefix)` MUST build on `ios::user::iri::app_cache_dir(prefix)` by pushing a `"tmp"` segment and opening the path with a trailing `'/'` (yielding `container:/Library/Caches/<prefix>/tmp/`).
