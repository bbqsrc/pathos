// Re-export all macOS items as iOS items.
// [spec:pathos:def:ios.container]
// [spec:pathos:req:ios.container.iri-builders]
pub use crate::macos::user::*;

// [spec:pathos:def:ios.container]
pub mod iri {
    use crate::Error;
    use iref::IriBuf;
    use std::convert::TryInto;

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub fn home_dir() -> IriBuf {
        IriBuf::new("container:/").unwrap()
    }

    // [spec:pathos:req:ios.container.iri-builders]
    #[inline]
    pub(super) fn library_dir<P: AsRef<str>>(x: &str, prefix: P) -> Result<IriBuf, Error> {
        let mut iri = IriBuf::new("container:/Library/").unwrap();

        for item in x.split("/") {
            iri.path_mut().push(item.try_into().unwrap());
        }

        for item in prefix.as_ref().split("/") {
            iri.path_mut().push(item.try_into().unwrap());
        }

        iri.path_mut().open();
        Ok(iri)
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
        let mut path = app_cache_dir(prefix)?;
        path.path_mut().push("tmp".try_into().unwrap());
        path.path_mut().open();
        Ok(path)
    }
}

#[cfg(all(target_os = "ios", test))]
mod tests {
    #[test]
    fn smoke_test() {
        println!("{:?}", super::iri::app_temporary_dir("meow").unwrap());
    }
}
