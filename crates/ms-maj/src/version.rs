//! Version numbers, as the releases write them: `v0.7.4` or `0.7.4`.

use semver::Version;

/// Nothing for a version that is not one: a trial (`essai-12`), or a program built at home.
pub fn lis(v: &str) -> Option<Version> {
    Version::parse(v.trim().trim_start_matches('v')).ok()
}

/// `Some(true)` when `nouvelle` comes after `ici`. Nothing when one of the two is not a version.
pub fn plus_recente(nouvelle: &str, ici: &str) -> Option<bool> {
    Some(lis(nouvelle)? > lis(ici)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert_eq!(plus_recente("v0.7.5", "0.7.4"), Some(true));
        assert_eq!(plus_recente("0.10.0", "0.9.9"), Some(true));
        assert_eq!(plus_recente("1.0.0", "1.0.0"), Some(false));
        assert_eq!(plus_recente("0.7.3", "0.7.4"), Some(false));
        // A test version comes before its release.
        assert_eq!(plus_recente("1.0.0", "1.0.0-rc.1"), Some(true));
        assert_eq!(plus_recente("0.8.0", "essai-12"), None);
        assert_eq!(plus_recente("", "0.7.4"), None);
    }
}
