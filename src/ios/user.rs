// Re-export all macOS items as iOS items.
// [spec:pathos:def:ios.container]
// [spec:pathos:req:ios.container.iri-builders]
pub use crate::macos::user::*;

// [spec:pathos:def:ios.container]
pub mod iri {
    use crate::Error;
    use iref::IriBuf;

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn home_dir() -> IriBuf {
        IriBuf::new("container:/".to_string()).unwrap()
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub(super) fn library_dir<P: AsRef<str>>(x: &str, prefix: P) -> Result<IriBuf, Error> {
        let raw = format!(
            "container:/Library/{}/{}/",
            x.trim_matches('/'),
            prefix.as_ref().trim_matches('/')
        );
        IriBuf::new(raw)
            .map_err(|e| Error::IriConversionFailed(crate::iri::Error::InvalidIri(e.to_string())))
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn app_config_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        library_dir("Preferences", prefix)
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn app_cache_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        library_dir("Caches", prefix)
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn app_log_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        library_dir("Logs", prefix)
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn app_temporary_dir<P: AsRef<str>>(prefix: P) -> Result<IriBuf, Error> {
        let raw = format!(
            "container:/Library/Caches/{}/tmp/",
            prefix.as_ref().trim_matches('/')
        );
        IriBuf::new(raw)
            .map_err(|e| Error::IriConversionFailed(crate::iri::Error::InvalidIri(e.to_string())))
    }
}

#[cfg(all(target_os = "ios", test))]
mod tests {
    #[test]
    fn smoke_test() {
        println!("{:?}", super::iri::app_temporary_dir("meow").unwrap());
    }
}
