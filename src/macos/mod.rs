// [spec:pathos:sem:macos.dirs.nsfilemanager-user-cache]
macro_rules! static_path {
    ($directory:path, $domain:path) => {{
        static CELL: std::sync::OnceLock<Result<PathBuf, $crate::Error>> =
            std::sync::OnceLock::new();
        CELL.get_or_init(|| {
            let fm = objc2_foundation::NSFileManager::defaultManager();
            let ns_url = fm
                .URLForDirectory_inDomain_appropriateForURL_create_error(
                    $directory, $domain, None, false,
                )
                .map_err(|_| $crate::Error::NotFound(stringify!($directory)))?;
            let ns_string = ns_url
                .path()
                .ok_or($crate::Error::NotFound(stringify!($directory)))?;
            Ok(PathBuf::from(ns_string.to_string()))
        })
    }};
    ($directory:path, $domain:path, $extra:tt) => {{
        static CELL: std::sync::OnceLock<Result<PathBuf, $crate::Error>> =
            std::sync::OnceLock::new();
        CELL.get_or_init(|| {
            let fm = objc2_foundation::NSFileManager::defaultManager();
            let ns_url = fm
                .URLForDirectory_inDomain_appropriateForURL_create_error(
                    $directory, $domain, None, false,
                )
                .map_err(|_| $crate::Error::NotFound(stringify!($directory)))?;
            let ns_string = ns_url
                .path()
                .ok_or($crate::Error::NotFound(stringify!($directory)))?;
            Ok(PathBuf::from(format!("{}/{}", ns_string, $extra)))
        })
    }};
}

// [spec:pathos:def:macos.dirs]
pub mod system;
pub mod user;
