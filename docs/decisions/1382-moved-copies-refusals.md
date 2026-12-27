---
issue: 1382
summary: "Moldability exports the part's own bodies by name, so check, the fixes and Make mold read a part in a moved component where it stands; a probe finds out in which coordinates SolidCraft takes a fix's points; copies are left out of check and check-part and named; the mesh refusal names a moved component only when the placement says so"
---

## CamCraftLabs#1382 - parts in a moved component, copies, and the refusal text

**Decided.** Six rules for the known limits that CamCraftLabs#1370 left open.

- The STEP export always names the part's bodies (`file.export_step` with `bodies`, in
  `component/design.rs`). SolidCraft then writes each body where it stands in the design. `check`,
  **Export report**, the two fixes and **Make mold** share this export, so all of them read a part
  in a moved or turned component at its place.
- `check` reads the components' own bodies and leaves out the copies. The reply names them under
  `bodies_left_out`, and the panel in its details. The fixes and Make mold take a design with one
  body and count the copies too, as before, so the panel offers no fix for a design with a copy.
- The fixes and Make mold plan in the design's coordinates. For a part in a moved component a probe
  (`frame.rs`) finds out how SolidCraft takes the points of a plugin's command: it scales the part
  about a point, compares the box after it with both readings, and deletes the step again. If the
  component list does not say where the part is, nothing is changed and `fix.place` says so.
- `check-part` reads the component list once and never asks SolidCraft for the mesh of a
  copy: with `bodies` naming a copy, the reply is a normal refusal that says to ask for
  the part under its own name; without `bodies`, the copies are left out, the rest is
  checked, and the reply names the copies under `bodies_left_out`, always present and
  empty when none was left out. The limit of 64 bodies counts what is checked.
- The refusal of a mesh that does not fit its faces has its own text
  (`error.direct.unfit`), which names no moved component. The text that names a moved
  component (`error.direct.mesh`) stays only for the part whose component the placement
  says is moved or turned. Both send the user to Moldability itself, which checks such a part.
- A finding's row names its bodies (`row_id.rs`): `<n>|<body>.<face>.<face>,<body>.<face>`, with `%`,
  `|`, `,` and `.` in a name written as `%25`, `%7C`, `%2C` and `%2E`. Before, it had the body's place
  in the list of the check. A row of the old form names no body of the design and is refused with
  "check it again". For a caller the row stays an id to give back to `show`, so the reply's `schema`
  stays 1.

**Why.** Without `bodies`, SolidCraft writes a design with components as an assembly: each part in its
component's own coordinates, with a transform beside it that our STEP reader does not apply. So the
check read the moved part at its old place. The schema of `file.export_step` says that an export with
`bodies` is flat. Measured on SolidCraft 0.68.0: the box of `tools/mold-parts/draft.json`, turned a
quarter turn and moved 100 mm in X, reads back at x = -30 to 30 without names and at x = 80 to 120 with
them, which is its place; a mesh body is left out with a warning both ways.

The points of a fix are the other half. The planned commands work on the moved box from
`solidcraft-cli run`, but in a plugin's call on 0.60.2 and 0.61.0 the draft found no face and the
fillet no edge (measured in the review of the pull request). The reason is in SolidCraft's source:
picks go from the design to the component only for the outermost command, and in a plugin that is
`plugin.run` itself. SolidCraft's commit 17f99b68e changed it; the source of 0.62.0 does not have it,
that of 0.67.1 and 0.68.0 does. A plugin cannot read the version, and before 0.71 a command that fails
ends the run, so trying one reading and then the other is not possible. A scale about a point works in
both readings, and the box after it differs.

A check of all copies as one part, with one parting plane, gave undercuts that the part does not have:
a clip and its copy 60 mm higher hide each other along the pull (measured in the same review). A copy
is the same part, so one check of it is enough.

SolidCraft 0.60.2 and 0.68.0 both answer `model.mesh` of a copy's name (`Pipe (Part:2)`) with "unknown
body", and a failed host call ends the caller's run (measured on both). `component.list` with `compact`
and `bodies` gives each component's own body names on both versions, so the owner of a name
is read from the list, not parsed from the name. A mesh that does not fit its faces has
other causes, such as a coarse mesh over a face or an open mesh, so one text for both
cases named the wrong cause.

A place in a list means a body only beside the very list that the check read. When `check` began to
leave out the copies, the tab Fix still looked the place up in the list that has them, so after each
check it took a copy for the next part. Measured on SolidCraft 0.68.0 with the plugin that CI built
before this was fixed: the copy had no face of that number, `select.set` was refused, and the whole check
failed.

**Dropped.** Looking the place up in the right list at each caller: the next change of a list breaks it
again. Refusing in `check` a part in a moved component and a design with a copy (the first form of
this change): `check-part` sends the user to `check` for just these parts, and a lid with four equal
clips could not be checked at all. Checking each copy where it stands, as one part (the second form):
the false undercuts above. Checking each copy by itself: the same findings again for each one, except
for a copy that is turned against the pull, which is not how it is molded. Applying the
transforms of the assembly in our STEP reader: more code for what SolidCraft does itself. Planning the
fixes in the component's coordinates, as up to 0.3.10: it is wrong on the later SolidCraft. Reading a
copy out of its name: SolidCraft changes the form of the name when it is not unique (#1321). Refusing
`check-part` entirely for a design with a copy: the part under its own name can still be checked, and
the issue asks for a normal reply.

**Cost to change.** The export and the probe's calls are in `component/design.rs`, the coordinates in
`frame.rs`, the copies in `in_place.rs` (`owning`, `own_and_copies`), `report.rs` (`left_out`) and
`component/part.rs`. When no SolidCraft before the change of the coordinates is supported, `Probe` can
go. The texts are `fix.place`, `summary.copies`, `error.check_part.copy` and `error.direct.unfit` in the
locales. The row is in `row_id.rs`; its tests are
`tests/row_id.rs` and the sequences `copies-around-another-part` and `copies-of-nested-components`. The
other tests are the package cases `check-moved-component`, `check-turned-component`,
`check-copy-design`, `check-copy-above`, `fix-draft-moved`, `fix-corners-moved`, `make-mold-moved`,
`check-part-copy-named` and `check-part-copy-omitted`, and `tests/frame.rs`, `tests/copies.rs`,
`tests/check_part.rs` and `tests/check_part_mesh.rs`.
