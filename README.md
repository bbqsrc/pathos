# pathos

[![Documentation](https://docs.rs/pathos/badge.svg)](https://docs.rs/pathos)
[![Actions Status](https://github.com/bbqsrc/pathos/workflows/CI/badge.svg)](https://github.com/bbqsrc/pathos/actions)

> _noun_ From Ancient Greek πάθος (páthos, “suffering”). The quality or property of anything which touches the feelings or excites emotions and passions, especially that which awakens tender emotions, such as pity, sorrow, and the like; contagious warmth of feeling, action, or expression; pathetic quality.

A natural Rust API for resolving OS-specific user and system application directories — including macOS, Windows, Linux/BSD (XDG & FHS), iOS, and Android — with strongly typed absolute paths and portable `file:` / `container:` IRIs.

## Features

- **Concrete, pure directory resolution** — `AppDirs::user("my-app")`, `AppDirs::system("my-app")`, and `UserDirs::new()` resolve paths cleanly without touching the filesystem.
- **Opt-in directory creation** — call `ensure_data_dir()`, `ensure_config_dir()`, `ensure_cache_dir()`, `ensure_log_dir()`, `ensure_temporary_dir()` (sets `0o700` on Unix), or `create_all()` when ready to materialize directories on disk.
- **Strongly typed absolute paths** — `AbsolutePath` / `AbsolutePathBuf` reject relative paths and `.`/`..` traversal segments at construction time.
- **Portable IRI encoding & decoding** — convert paths to RFC 3986 `file:` IRIs (or automatic `container:` IRIs inside iOS/Android app sandboxes) via `AbsolutePath::to_iri()`, and decode `&Iri` / `IriBuf` back with `IriExt::to_absolute_path_buf()`.
- **Optional `serde` support** — enable the `serde` feature for `PortablePath`, which serializes as a portable IRI string and validates on deserialization.
- **Full XDG & platform-specific modules** — use `pathos::{user, system}` for the host platform, or access `pathos::xdg` and OS submodules (`macos`, `windows`, `linux`, `ios`, `android`) directly.

## Usage

Add `pathos` to your `Cargo.toml` (MSRV: Rust 1.89, edition 2024):

```toml
[dependencies]
pathos = "0.4"
```

### Resolving and creating application directories

```rust
use pathos::AppDirs;

let dirs = AppDirs::user("my-app")?;

// Path getters are pure and perform no filesystem writes:
let config_file = dirs.config_dir().join("settings.toml");

// Create directories explicitly when needed:
let cache_dir = dirs.ensure_cache_dir()?;
dirs.create_all()?;
```

For quick single-directory lookups, thin shorthands live under `pathos::user` and `pathos::system`:

```rust
let data = pathos::user::app_data_dir("my-app")?;
let home = pathos::user::home_dir()?;
```

### Portable IRIs and `serde`

```rust
use pathos::{AbsolutePath, AppDirs, IriExt};

let dirs = AppDirs::user("my-app")?;

// Produces `container:/...` inside iOS/Android sandboxes, `file:///...` elsewhere:
let iri = dirs.data_iri()?;
let roundtripped = iri.to_absolute_path_buf()?;
assert_eq!(&*roundtripped, dirs.data_dir());
```

With `features = ["serde"]`, wrap `AbsolutePathBuf` in `PortablePath` to persist portable IRIs directly inside config structs:

```toml
[dependencies]
pathos = { version = "0.4", features = ["serde"] }
```

```rust
use pathos::PortablePath;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct AppConfig {
    data_dir: PortablePath,
}
```

### Android container initialization

Android sandboxes do not expose their app data root through standard environment variables. Initialize the container path once at app startup from Kotlin/Java (via FFI `pathos_set_container_path`) or Rust (`pathos::android::user::set_container_path`) using `Context.getDataDir()`:

```rust
#[cfg(target_os = "android")]
pathos::android::user::set_container_path("/data/user/0/com.example.app")?;
```

## Directory Layout by Platform

`<prefix>` is the relative application identifier passed to `AppDirs::user(prefix)` / `AppDirs::system(prefix)` (e.g. `"my-app"` or `"Acme/My App"`).

### User directories (`AppDirs::user("<prefix>")`)

| Platform | `data_dir` | `config_dir` | `cache_dir` | `log_dir` | `temporary_dir` |
| --- | --- | --- | --- | --- | --- |
| **Linux / BSD (XDG)** | `$XDG_DATA_HOME/<prefix>` (`~/.local/share/<prefix>`) | `$XDG_CONFIG_HOME/<prefix>` (`~/.config/<prefix>`) | `$XDG_CACHE_HOME/<prefix>` (`~/.cache/<prefix>`) | `<data_dir>/log` | `<cache_dir>/tmp` |
| **macOS** | `~/Library/Application Support/<prefix>` | `<data_dir>/config` | `~/Library/Caches/<prefix>` | `~/Library/Logs/<prefix>` | `<cache_dir>/tmp` |
| **Windows** | `%APPDATA%\<prefix>` (`RoamingAppData`) | `<data_dir>\config` | `%LOCALAPPDATA%\<prefix>\cache` (`LocalAppData`) | `<data_dir>\log` | `<cache_dir>\tmp` |
| **iOS** | `<container>/Library/Application Support/<prefix>` | `<data_dir>/config` | `<container>/Library/Caches/<prefix>` | `<container>/Library/Logs/<prefix>` | `<cache_dir>/tmp` |
| **Android** | `<container>/files/data/<prefix>` | `<container>/files/config/<prefix>` | `<container>/cache/<prefix>` | `<container>/files/log/<prefix>` | `<cache_dir>/tmp` |

### System directories (`AppDirs::system("<prefix>")`)

| Platform | `data_dir` | `config_dir` | `cache_dir` | `log_dir` | `temporary_dir` |
| --- | --- | --- | --- | --- | --- |
| **Linux / BSD (FHS)** | `/usr/share/<prefix>` | `/etc/<prefix>` | `/var/cache/<prefix>` | `/var/log/<prefix>` | `/var/tmp/<prefix>` |
| **macOS** | `/Library/Application Support/<prefix>` | `<data_dir>/config` | `/Library/Caches/<prefix>` | `/Library/Logs/<prefix>` | `<cache_dir>/tmp` |
| **Windows** | `%ProgramData%\<prefix>` | `<data_dir>\config` | `<data_dir>\cache` | `<data_dir>\log` | `<cache_dir>\tmp` |
| **iOS** | Same as macOS system layout | `<data_dir>/config` | `/Library/Caches/<prefix>` | `/Library/Logs/<prefix>` | `<cache_dir>/tmp` |
| **Android** | Returns `Error::NotFound` | Returns `Error::NotFound` | Returns `Error::NotFound` | Returns `Error::NotFound` | Returns `Error::NotFound` |

## Cargo Features

| Feature | Description |
| --- | --- |
| `serde` | Enables `PortablePath` with `serde::Serialize` and `serde::Deserialize`. |
| `xdg` | Exposes `pathos::xdg` on non-Unix platforms. |
| `linux` | Exposes `pathos::linux` on non-Linux platforms (implies `xdg`). |
| `ios` | Exposes `pathos::ios` on Apple targets. |
| `android` | Exposes `pathos::android` on Unix targets (enables `log`). |

## Where is this used?

* [box](https://github.com/bbqsrc/box) - a modern replacement for the zip file format
* [pahkat](https://github.com/divvun/pahkat) - a cross-platform package management system

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
