use std::path::Path;

use crate::Error;

// [spec:pathos:def:android.container+1]
pub(crate) fn app_dirs<P: AsRef<Path>>(_prefix: P) -> Result<crate::AppDirs, Error> {
    Err(Error::NotFound("Android system directories"))
}

// [spec:pathos:def:android.container+1]
crate::define_app_dir_shorthands!();

#[cfg(test)]
mod tests {
    use super::*;

    // [spec:pathos:def:android.container+1/test]
    #[test]
    fn android_system_returns_not_found() {
        assert!(matches!(
            AppDirs::new("my-app"),
            Err(Error::NotFound("Android system directories"))
        ));
        assert!(matches!(
            app_data_dir("my-app"),
            Err(Error::NotFound("Android system directories"))
        ));
        assert!(matches!(
            iri::app_cache_dir("my-app"),
            Err(Error::NotFound("Android system directories"))
        ));
    }
}
