//! The SolidCraft release that the plugins are built and tested with (CamCraftLabs#1338), read from
//! the one file that the CI and the install scripts read too, tools/solidcraft-cli/pin.env. Each
//! plugin's `min_host_version` is this one, so that it promises only what is tested.
//! Provenance: our own code.

/// The version of tools/solidcraft-cli/pin.env, `major.minor.patch`.
pub const SOLIDCRAFT: &str = version(include_str!("../../../tools/solidcraft-cli/pin.env"));

const KEY: &str = "SOLIDCRAFT_VERSION=";

/// The value of the first line of `pin`; empty when that line is another one, which the test refuses.
const fn version(pin: &'static str) -> &'static str {
    let (key, text) = (KEY.as_bytes(), pin.as_bytes());
    let mut at = 0;
    while at < key.len() {
        if at >= text.len() || text[at] != key[at] {
            return "";
        }
        at += 1;
    }
    let mut end = at;
    while end < text.len() && text[end] != b'\n' {
        end += 1;
    }
    pin.split_at(end).0.split_at(at).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pin_is_a_stable_version() {
        let parts: Vec<&str> = SOLIDCRAFT.split('.').collect();
        assert_eq!(parts.len(), 3, "{SOLIDCRAFT:?}");
        for p in parts {
            assert!(p.parse::<u32>().is_ok(), "{SOLIDCRAFT:?}");
        }
    }

    #[test]
    fn only_the_first_line_counts() {
        assert_eq!(version("SOLIDCRAFT_VERSION=1.2.3\nSUM=4\n"), "1.2.3");
        assert_eq!(version("SOLIDCRAFT_VERSION=1.2.3"), "1.2.3");
        assert_eq!(version("SUM=4\nSOLIDCRAFT_VERSION=1.2.3\n"), "");
        assert_eq!(version("SOLID"), "");
    }
}
