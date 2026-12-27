//! Which bodies of a design are copies: a component that is placed more than once has its own body at
//! the first placement, and a copy of it at each other one (CamCraftLabs#1382, #1446). The Moldability
//! plugin shares it.
//! Provenance: our own code; the reply is that of SolidCraft's documented command `component.list`
//! (its schema).

use serde_json::Value;

/// The component that owns the body name in `list` (the one whose `bodies` holds it), or None:
/// the name is a copy such as `Block (Part:2)`, or the list does not say.
pub fn owning(list: &Value, name: &str) -> Option<u64> {
    let components = list["components"].as_array()?;
    for c in components {
        let owned = c["bodies"]
            .as_array()
            .is_some_and(|bodies| bodies.iter().any(|b| b.as_str() == Some(name)));
        if owned {
            return c["id"].as_u64();
        }
    }
    None
}

/// The bodies `all` of a design as its components' own bodies and the copies, each in their order.
/// When the list names none of them as a component's own, nothing is taken for a copy.
pub fn own_and_copies(list: &Value, all: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (own, copies): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|name| owning(list, name).is_some());
    if own.is_empty() {
        (copies, own)
    } else {
        (own, copies)
    }
}
