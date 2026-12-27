//! One SolidCraft for every plugin (CamCraftLabs#1338): the pin of tools/solidcraft-cli, the scripts
//! that hand over to it, and the texts and manifests that name it. Original tests.

use super::{each, read, read_root};

#[test]
fn the_tools_are_pinned_with_their_digests() {
    // Every plugin's script hands over to the one of tools/solidcraft-cli, at the CamCraftLabs commit
    // that the release workflow checked out, and names no version or digest of its own.
    each(|repo, id| {
        let script = read("repo/ci/install-tools.sh");
        let checkout = if id == "nc2sc" { "labs" } else { "src" };
        assert!(
            script.contains(&format!("*) labs=$here/../{checkout} ;;")),
            "{repo}"
        );
        assert!(
            script.contains("exec sh \"$labs/tools/solidcraft-cli/install.sh\" \"$@\""),
            "{repo}"
        );
        for word in ["_VERSION=", "SHA256=", "curl", "https://"] {
            assert!(!script.contains(word), "{repo}: {word}");
        }
    });
    let pin = read_root("tools/solidcraft-cli/pin.env");
    let script = read_root("tools/solidcraft-cli/install.sh");
    let both = format!("{pin}{script}");
    for tool in ["SOLIDCRAFT", "WASM_TOOLS"] {
        let values = |key: String| -> Vec<&str> {
            both.lines()
                .filter(|l| l.starts_with(&key))
                .filter_map(|l| l.split_once('=').map(|(_, v)| v))
                .collect()
        };
        let versions = values(format!("{tool}_VERSION"));
        assert_eq!(versions.len(), 1, "{tool}: {versions:?}");
        assert!(
            plugin_release::version::Version::parse(versions[0]).is_ok(),
            "{tool}: {versions:?}"
        );
        let sums = values(format!("{tool}_SHA256_"));
        assert!(!sums.is_empty(), "{tool}");
        for sha in sums {
            assert_eq!(sha.len(), 64, "{tool}");
            assert!(
                sha.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "{tool}"
            );
        }
    }
    // Checked before it is unpacked, and SolidCraft comes from its own repository only.
    let at = |needle: &str| script.find(needle).unwrap_or_else(|| panic!("{needle}"));
    assert!(at("sha256sum -c") < at("tar -xzf") && at("sha256sum -c") < at("unzip -q"));
    assert!(script.contains("https://github.com/tangency-labs/solidcraft/releases/download/"));
    assert_eq!(both.matches("solidcraft/releases/download").count(), 1);
}

/// The SolidCraft version of tools/solidcraft-cli/pin.env.
pub fn solidcraft() -> String {
    let pin = read_root("tools/solidcraft-cli/pin.env");
    let first = pin.lines().next().unwrap_or_default();
    let version = first.strip_prefix("SOLIDCRAFT_VERSION=");
    version.expect("the version is the first line").to_string()
}

#[test]
fn the_texts_of_the_next_release_name_the_tested_solidcraft() {
    // nc2sc's `min_host_version` is in mkinney/nc2sc, so its texts follow that repository.
    let need = format!("You need SolidCraft {} or later", solidcraft());
    for file in [
        "release/solidcraft-machinability/repo/README.md",
        "release/solidcraft-machinability/repo/docs/workshop.md",
        "release/solidcraft-moldability/repo/README.md",
        "release/solidcraft-moldability/repo/docs/workshop.md",
        "release/solidcraft-make-parametric/repo/README.md",
        "release/solidcraft-make-parametric/repo/docs/workshop.md",
        "release/solidcraft-shop-recipes/repo/README.md",
    ] {
        assert!(read_root(file).contains(&need), "{file}: {need}");
    }
    let guide = read_root("docs/machinability-plugin.md");
    let need = format!("You need SolidCraft {} or newer", solidcraft());
    assert!(guide.contains(&need), "{need}");
    // Each plugin's manifest takes its minimum from the same place.
    for id in [
        "machinability",
        "moldability",
        "make-parametric",
        "shop-recipes",
    ] {
        let manifest = read_root(&format!("crates/{id}-plugin/src/manifest.rs"));
        assert!(
            manifest.contains("MIN_HOST_VERSION: &str = plugin_panel::host::SOLIDCRAFT;"),
            "{id}"
        );
    }
}
