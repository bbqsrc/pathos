use std::path::Path;

#[allow(dead_code)]
pub(crate) fn app_dirs<P: AsRef<Path>>(_prefix: P) -> Result<crate::AppDirs, crate::Error> {
    Err(crate::Error::NotFound("Android system directories"))
}
