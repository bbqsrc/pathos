// [spec:pathos:def:windows.dirs]
// [spec:pathos:sem:windows.dirs.known-folder-user-layout]
macro_rules! windows_path {
    ($folderid:path) => {{
        static CELL: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
        CELL.get_or_init(|| windirs::known_folder_path($folderid).ok())
    }};
}

// [spec:pathos:def:windows.dirs]
pub mod system;
pub mod user;
