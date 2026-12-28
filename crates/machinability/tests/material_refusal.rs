//! The refusal of a material the list does not know names the materials of the list as the rating
//! dialog shows them, with no file name, field name, id or command in it (CamCraftLabs#1503).
//! Provenance: our own tests against data/machinability/.

use machinability::material;

#[test]
fn an_unknown_material_is_refused_with_the_names_of_the_list() {
    let e = material::lookup("unobtainium").expect_err("no such material");
    assert!(e.contains("No material 'unobtainium'"), "{e}");
    // The materials that do go with it, as the rating dialog shows them.
    assert!(e.contains("Aluminium 6061-T6"), "{e}");
    assert!(e.contains("Mild steel 1018 (cold-rolled / CRS)"), "{e}");
    // No file name, field name, id or command of the list is in the refusal.
    for hidden in [
        "aluminum-6061",
        "machinability",
        "material_list",
        "materials.json",
    ] {
        assert!(!e.contains(hidden), "{e}");
    }
}

#[test]
fn a_material_is_found_by_the_name_the_dialog_shows() {
    use machinability::material_list::by_name;
    // The name of the rating dialog, and a shop name of it (CamCraftLabs#1503).
    assert_eq!(
        by_name("Aluminium 6061-T6").as_deref(),
        Some("aluminum-6061")
    );
    assert_eq!(by_name("t351").as_deref(), Some("aluminum-2024"));
    assert_eq!(
        by_name("Aluminium 2024-T3").as_deref(),
        Some("aluminum-2024")
    );
    // An id is the lookup's, not this one's; nothing by that name is none.
    assert_eq!(by_name("aluminum-6061"), None);
    assert_eq!(by_name("unobtainium"), None);
}
