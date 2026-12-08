// [spec:pathos:def:ios.container+1]
// [spec:pathos:req:ios.container.iri-builders+1]
pub use crate::macos::user::*;

// [spec:pathos:def:ios.container+1]
pub mod iri {
    use std::path::Path;

    use iref::IriBuf;

    use crate::Error;
    use crate::path::absolute::build_container_iri;

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn home_dir() -> IriBuf {
        IriBuf::new("container:/".to_string()).expect("static container IRI is valid")
    }

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn app_data_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["Library", "Application Support"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn app_config_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(
            &["Library", "Application Support"],
            prefix.as_ref(),
            &["config"],
        )
    }

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn app_cache_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["Library", "Caches"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn app_log_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["Library", "Logs"], prefix.as_ref(), &[])
    }

    // [spec:pathos:req:ios.container.iri-builders+1]
    #[inline]
    pub fn app_temporary_dir<P: AsRef<Path>>(prefix: P) -> Result<IriBuf, Error> {
        build_container_iri(&["Library", "Caches"], prefix.as_ref(), &["tmp"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [spec:pathos:def:ios.container+1/test]
    // [spec:pathos:req:ios.container.iri-builders+1/test]
    #[test]
    fn ios_container_iri_builders_and_reexports() {
        assert_eq!(iri::home_dir().as_str(), "container:/");
        let prefix = "Special Company/My App_1.0";
        assert_eq!(
            iri::app_data_dir(prefix).unwrap().as_str(),
            "container:/Library/Application%20Support/Special%20Company/My%20App_1.0/"
        );
        assert_eq!(
            iri::app_config_dir(prefix).unwrap().as_str(),
            "container:/Library/Application%20Support/Special%20Company/My%20App_1.0/config/"
        );
        assert_eq!(
            iri::app_cache_dir(prefix).unwrap().as_str(),
            "container:/Library/Caches/Special%20Company/My%20App_1.0/"
        );
        assert_eq!(
            iri::app_temporary_dir(prefix).unwrap().as_str(),
            "container:/Library/Caches/Special%20Company/My%20App_1.0/tmp/"
        );
        assert_eq!(
            iri::app_log_dir(prefix).unwrap().as_str(),
            "container:/Library/Logs/Special%20Company/My%20App_1.0/"
        );
        assert!(matches!(
            iri::app_cache_dir("../escape"),
            Err(crate::Error::PathNotAbsolute(_))
        ));
        assert!(matches!(
            iri::app_cache_dir("/etc"),
            Err(crate::Error::PathNotAbsolute(_))
        ));

        let app = AppDirs::new("pathos-ios-test").unwrap();
        assert_eq!(
            app.data_dir(),
            app_data_dir("pathos-ios-test").unwrap().as_ref()
        );
        let sys_app = super::super::system::AppDirs::new("pathos-ios-test").unwrap();
        assert_eq!(
            sys_app.config_dir(),
            super::super::system::app_config_dir("pathos-ios-test")
                .unwrap()
                .as_ref()
        );
    }
}
