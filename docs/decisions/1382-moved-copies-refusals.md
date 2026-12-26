---
issue: 1382
summary: "Moldability exports the part's bodies by name, so check, the fixes and Make mold read a part in a moved component, and each copy, where it stands; check-part never asks for a copy, leaves it out or refuses it by name; the mesh refusal names a moved component only when the placement says so"
---

## CamCraftLabs#1382 - parts in a moved component, copies in check-part, and the refusal text

**Decided.** Three rules for the known limits that CamCraftLabs#1370 left open.

- The STEP export always names the part's bodies (`file.export_step` with `bodies`, in
  `component/design.rs`). SolidCraft then writes each body where it stands in the design. `check`,
  **Export report**, the two fixes and **Make mold** share this export, so all of them read a part
  in a moved or turned component at its place, and `check` reads each copy of a component at its own
  (the fixes and Make mold take a design with one body, as before).
- `check-part` reads the component list once and never asks SolidCraft for the mesh of a
  copy: with `bodies` naming a copy, the reply is a normal refusal that says to ask for
  the part under its own name; without `bodies`, the copies are left out, the rest is
  checked, and the reply names the copies under `bodies_left_out`, always present and
  empty when none was left out.
- The refusal of a mesh that does not fit its faces has its own text
  (`error.direct.unfit`), which names no moved component. The text that names a moved
  component (`error.direct.mesh`) stays only for the part whose component the placement
  says is moved or turned. Both send the user to Moldability itself, which checks such a part.

**Why.** Without `bodies`, SolidCraft writes a design with components as an assembly: each part in its
component's own coordinates, with a transform beside it that our STEP reader does not apply. So the
check read the moved part at its old place. The schema of `file.export_step` says that an export with
`bodies` is flat. Measured on SolidCraft 0.68.0: the box of `tools/mold-parts/draft.json`, turned a
quarter turn and moved 100 mm in X, reads back at x = -30 to 30 without names and at x = 80 to 120 with
them, which is its place; a design with a copy gives one solid without names and two with them, in the
order of `inspect.measure`; a mesh body is left out with a warning both ways. The planned commands of
both fixes work on the moved box, and the mold of the moved boss part has the same two volumes as the
mold of the part in place. SolidCraft 0.60.2 runs the same package cases in CI.

SolidCraft 0.60.2 and 0.68.0 both answer `model.mesh` of a copy's name (`Pipe (Part:2)`) with "unknown
body", and a failed host call ends the caller's run (measured on both). `component.list` with `compact`
and `bodies` gives each component's own body names on both versions, so the owner of a name
is read from the list, not parsed from the name. A mesh that does not fit its faces has
other causes, such as a coarse mesh over a face or an open mesh, so one text for both
cases named the wrong cause.

**Dropped.** Refusing in `check` a part in a moved component and a design with a copy (the first form of
this change): `check-part` sends the user to `check` for just these parts, a lid with four equal clips
could not be checked at all, and the fixes and Make mold would each need the same guard. Applying the
transforms of the assembly in our STEP reader: more code for what SolidCraft does itself. `file.export`
for the export with names, as before for a design with fixture bodies: one command does both, so the
plugin asks for one command less. Reading a copy out of its name: SolidCraft changes the form of the
name when it is not unique (#1321). Refusing `check-part` entirely for a design with a copy: the part
under its own name can still be checked, and the issue asks for a normal reply.

**Cost to change.** The export is one function (`component/design.rs`). The copies are in `in_place.rs`
(`owning`) and `component/part.rs`. The texts are `error.check_part.copy` and `error.direct.unfit` in
the locales. The tests are the package cases `check-moved-component`, `check-turned-component`,
`check-copy-design`, `fix-draft-moved`, `fix-corners-moved`, `make-mold-moved`, `check-part-copy-named`
and `check-part-copy-omitted`, and `tests/check_part.rs` and `tests/check_part_mesh.rs`.
