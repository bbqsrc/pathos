# iOS Directory Re-exports and Container IRIs

## Module Structure and Re-export Surface

> [spec:pathos:def:ios.container+1]
> The `pathos::ios` module (compiled when `target_os = "ios"` or `all(target_vendor = "apple", feature = "ios")`) exposes `ios::system` and `ios::user`. `ios::system` re-exports all public items from `crate::macos::system`. `ios::user` glob-re-exports all public items from `crate::macos::user` and shadows `iri` with `ios::user::iri` containing `home_dir` and all five `app_{data,config,cache,log,temporary}_dir` builders.

## Re-export Delegation and Shadowed Container IRI Builders

> [spec:pathos:req:ios.container.iri-builders+1]
> `ios::system` MUST delegate its entire public surface to `crate::macos::system::*`, and `ios::user` MUST delegate its public surface to `crate::macos::user::*` except for `iri`, which `ios::user::iri` MUST shadow with `container:`-scheme IRI builders. `ios::user::iri::home_dir()` MUST return `IriBuf` for `"container:/"`. `ios::user::iri::app_{data,config,cache,log,temporary}_dir<P: AsRef<Path>>` MUST reject absolute or `.`/`..` prefixes with `Error::PathNotAbsolute`, percent-encode each path segment with the RFC 3986 path-segment set (never panicking on spaces or special characters), and construct open (trailing-slash) `container:` IRIs aligned with `macos::user::AppDirs`:
> - `app_data_dir(prefix)`: `container:/Library/Application%20Support/<prefix>/`
> - `app_config_dir(prefix)`: `container:/Library/Application%20Support/<prefix>/config/`
> - `app_cache_dir(prefix)`: `container:/Library/Caches/<prefix>/`
> - `app_temporary_dir(prefix)`: `container:/Library/Caches/<prefix>/tmp/`
> - `app_log_dir(prefix)`: `container:/Library/Logs/<prefix>/`
