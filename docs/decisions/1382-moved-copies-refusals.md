---
issue: 1382
summary: "check refuses a design whose part is in a moved component or that holds a copy; check-part never asks for a copy, leaves it out or refuses it by name; the mesh refusal names a moved component only when the placement says so"
---

## CamCraftLabs#1382 - check in a moved component, copies in check-part, and the refusal text

**Decided.** Three rules for the known limits that CamCraftLabs#1370 left open.

- `check` refuses a design whose part is in a component that is moved or turned, and a
  design that holds a copy of a component, before the STEP export. In the panel the
  refusal is the normal one (`checked: false` with the problem and what to do); called as
  a command, it is a command error. The place of a body comes from `component.list`, as
  in `check-part` (CamCraftLabs#1321): a body under its own name is at the first
  placement of its component, and a name the list does not own is a copy.
- `check-part` reads the component list once and never asks SolidCraft for the mesh of a
  copy: with `bodies` naming a copy, the reply is a normal refusal that says to ask for
  the part under its own name; without `bodies`, the copies are left out, the rest is
  checked, and the reply names the copies under `bodies_left_out`, always present and
  empty when none was left out.
- The refusal of a mesh that does not fit its faces has its own text
  (`error.direct.unfit`), which names no moved component. The text that names a moved
  component (`error.direct.mesh`) stays only for the part whose component the placement
  says is moved or turned.

**Why.** The STEP export holds a part in its component's own coordinates: the bottle of
#1370, moved 100 mm in X, reads back around x = 0, on SolidCraft 0.60.2 and 0.68.0, so
the findings would be at the old place. SolidCraft 0.60.2 and 0.68.0 both answer
`model.mesh` of a copy's name (`Pipe (Part:2)`) with "unknown body", and a failed host
call ends the caller's run (measured on both). `component.list` with `compact` and
`bodies` gives each component's own body names on both versions, so the owner of a name
is read from the list, not parsed from the name. A mesh that does not fit its faces has
other causes, such as a coarse mesh over a face or an open mesh, so one text for both
cases named the wrong cause.

**Accepted.** `check` refuses a whole design that holds a copy, although the part under
its own name could be exported: the check reads the design as one part, and the export
holds the part in its component's own coordinates, where a copy has no place of its own.
A caller that wants such a part checked calls `check-part` with the body's own name.

**Dropped.** Moving the mesh or the brep into the design with the placement: the STEP
brep gives no body attribution, and #1321 already dropped this ("a component can have
more than one, and a refusal is safe"). Reading a copy out of its name: SolidCraft
changes the form of the name when it is not unique (#1321). Refusing `check-part`
entirely for a design with a copy: the part under its own name can still be checked, and
the issue asks for a normal reply. One text for the two refusals of a mesh: the issue
asks that the refusal name a moved component only when the component is moved or turned.

**Cost to change.** Contained in `in_place.rs` (`place`, `owning`), `component.rs`
(`run_check`) and `component/part.rs`. The texts are `error.check.moved`,
`error.check.copy`, `error.check_part.copy`, `error.direct.unfit` and the two
`failure.*.todo` in the locales. The tests are `tests/check_part_mesh.rs`,
`tests/check_part.rs`, `tests/translations.rs` and the package cases
`check-moved-component.json`, `check-copy-design.json`, `check-part-copy-named.json` and
`check-part-copy-omitted.json`.
