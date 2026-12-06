//! Port of validator.js `src/lib/isSemVer.js`.

use crate::js::re;

/// Whether `s` is a semantic version (<https://semver.org/>), with optional pre-release and
/// build metadata.
///
/// ```
/// assert!(validatorjs_rs::is_sem_ver("1.0.0-alpha.1+build.5"));
/// assert!(!validatorjs_rs::is_sem_ver("1.0"));
/// ```
pub fn is_sem_ver(s: &str) -> bool {
    re!(
        concat!(
            r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)",
            r"(?:-((?:0|[1-9]\d*|\d*[a-z-][0-9a-z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-z-][0-9a-z-]*))*))",
            r"?(?:\+([0-9a-z-]+(?:\.[0-9a-z-]+)*))?$",
        ),
        "i"
    )
    .test(s)
}
