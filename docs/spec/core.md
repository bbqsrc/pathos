# Core Contract

Core concrete directory types, unified error type, and platform module re-exports defined in `src/lib.rs`.

## Public API Surface

> [spec:pathos:def:core.contract+1]
> The crate root re-exports `pub use iref;` along with `AbsolutePath`, `AbsolutePathBuf`, `AbsolutePathExt`, `AbsolutePathBufExt`, `IriExt`, and `IriBufExt`. It defines the `#[non_exhaustive]` unified `Error` enum (deriving `Clone`, `Debug`, and `thiserror::Error`) with variants `NotFound(&'static str)`, `CreateDirectoryFailed(Arc<std::io::Error>, PathBuf)`, `IriConversionFailed(crate::iri::Error)` (via `From`), `PathNotAbsolute(crate::path::absolute::TryFromError)` (via `From`), and `ContainerNotInitialized`. It defines two concrete structs deriving `Debug`, `Clone`, `PartialEq`, and `Eq`: `AppDirs` (constructed via `AppDirs::user(prefix)` and `AppDirs::system(prefix)` with pure `&AbsolutePath` getters `data_dir`, `config_dir`, `cache_dir`, `log_dir`, `temporary_dir`, explicit creation methods `create_all` and `ensure_{data,config,cache,log,temporary}_dir`, and portable IRI methods `{data,config,cache,log,temporary}_iri`) and `UserDirs` (constructed via `UserDirs::new()` with pure `&AbsolutePath` getters `home_dir`, `data_dir`, `cache_dir`).

## Platform Module Gating, Re-exports, and Pure Facade

> [spec:pathos:req:core.contract.platform-reexports+1]
> The crate root MUST unconditionally expose `iri` and `path`. Platform modules MUST be gated so `--all-features` compiles on every host: `xdg` on `any(unix, feature = "xdg")`, `linux` on `any(target_os = "linux", feature = "linux")` (with Cargo feature `linux = ["xdg"]`), `macos` on `target_vendor = "apple"`, `ios` on `any(target_os = "ios", all(target_vendor = "apple", feature = "ios"))`, `windows` on `windows`, and `android` on `any(target_os = "android", all(unix, feature = "android"))`. On `android`, `ios`, `linux`, `macos`, `windows`, and non-Linux `unix` targets (which MUST fall back to `linux`'s XDG/FHS provider), the crate root MUST expose `pathos::user` and `pathos::system` with uniform pure free-function shorthands accepting `P: AsRef<Path>` and returning `Result<AbsolutePathBuf, Error>` (and `Result<IriBuf, Error>` under `iri`), with no filesystem writes during path resolution. `AppDirs::create_all` and `AppDirs::ensure_temporary_dir` MUST create directories via `std::fs::create_dir_all`, set Unix permissions `0o700` on `temporary_dir`, and map I/O errors into `Error::CreateDirectoryFailed(Arc::new(err), path)`.
