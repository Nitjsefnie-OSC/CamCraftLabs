---
issue: 1338
summary: "One SolidCraft for all: tools/solidcraft-cli/pin.env has the version (0.74.0) and the sums; the CI, the install and package scripts and each plugin's min_host_version read it; a daily workflow opens an issue for a newer stable release"
---

## CamCraftLabs#1338 - one SolidCraft version, the newest

**Decided.**

- `tools/solidcraft-cli/pin.env` is the one place with the SolidCraft version and the SHA-256 of its command line tool. It
  is 0.74.0, the newest stable release on 2026-12-27. `install.sh` beside it does the work of the seven install scripts that
  each had a version of their own (0.58.0, 0.60.2, 0.67.0 and 0.73.0); they now hand over to it. `require.sh` stops a package
  script that finds another SolidCraft.
- `min_host_version` of Machinability, Moldability, Make Parametric and Shop Recipes is that version, from the same file
  (`crates/plugin-panel/src/host.rs`). A plugin promises only what is tested.
- The files come from `github.com/tangency-labs/solidcraft` only, and are checked before they are unpacked.
- `solidcraft-newest.yml` looks once a day for a newer stable release and opens one issue, or updates the open one. Its token
  can read the code and write issues. It never changes the pin: a new version goes through a pull request and its tests.
- What was there for older versions only is gone: the probe that found out in which coordinates SolidCraft takes a fix's points
  (Moldability, CamCraftLabs#1382).
- Both plugins ask for a flat STEP file when they name bodies: `persistent_face_names: true` beside `bodies`
  (`frame::export_in_place`).

**What differs on 0.74.0.** Four differences, found in CI. The first two are mended, the last two are SolidCraft's own:

- `file.export_step` with `bodies` wrote each body where it stands in the design. Since SolidCraft's pull request 33886 it
  keeps the components, so the file is an assembly with each part in its component's own coordinates, and our STEP reader
  does not apply the transforms. Moldability then checked a turned part at its old place (`check-turned-component`) and its fixes
  found no face (`fix-draft-moved`, `fix-corners-moved`). Named faces are still written in a flat file from the placed model
  (the command's own description, and `export_step_edition` in `crates/engine/src/cmd/file.rs`, v0.74.0), so both plugins
  ask for them; the names are not read.
- A cut that names no body is refused for a part in a component that is not the active one ("there is no body to cut or
  intersect in component"), as in 0.60.2; 0.73.0 took it. So each cut of a corner relief goes on naming the body
  (`fix-moved-relief`, CamCraftLabs#1446).
- In a design whose bodies were moved from one component to another, the first change after it is opened can make a Body
  Transfer fail ("no longer belongs to transfer source component"), SolidCraft's issue 41612. Make Parametric then refuses
  its Apply and changes nothing. The run on SolidCraft's designs meets it in `SELENE-showcase`. It now types the same numbers
  by hand when an Apply is refused for a feature that fails, and takes it for a limit only when the same feature fails with
  the same words; the 120 groups that were applied there on 0.67.0 are none until SolidCraft has mended it.
- Opening `SELENE-functional` takes more than 13 GB (measured in CI), and the CI machine went down with no cause in the log. The
  two largest designs now run one after the other, and a guard (`ci/corpus_memory.py`) stops the largest SolidCraft before
  the memory is used up. The design is listed as not opened; on 0.67.0 it opened, and no plugin could list its numbers.

**Why.** The CI used four versions, and the versions that the plugins promised (0.60.2 and 0.67.0) were not the ones that
their click sequences ran on. SolidCraft brings a new release almost every day, so a table of supported versions cannot be
kept true. The old install address, `github.com/bherbruck/solidcraft`, is the former name of the same repository: GitHub gives
the same repository id for both, and forwards. A forward ends when someone makes a new repository under the old name.

**Dropped.** A test of the oldest and the newest version: twice the CI time, and the versions between stay untested.
A workflow that changes the pin itself: it would need the right to write code, and a new SolidCraft can change what a test sees.
`structure: products` for the flat file: it is an assembly too, with one product for each body. Applying the transforms in our
STEP reader: more code for what SolidCraft does itself, as in CamCraftLabs#1382.
The version in each plugin repository's own `ci/install-tools.sh`: the release workflow has the CamCraftLabs commit already,
and builds with it.

Kept, because 0.74.0 needs it or because it is no work for an old version: the test of a fillet with `timeline.add`
(`partial.rs`), whose reply has the feature and the reason; the recorded features for a part in a moved component
(`placed.rs`), which take the points as the rating has them; and the estimate of a mesh's size (`mesh_size.rs`), which chooses
how fine a mesh is asked for. Comments that say what was read or measured in an older version stay: they say where a fact is from.

**Not covered.** `min_host_version` of nc2sc is in `mkinney/nc2sc`, so its texts here still say 0.67.0; its release is
rehearsed on the pinned version. The design reader of the web pages builds SolidCraft's engine from a commit of its own
(`crates/machinability-sc/Cargo.toml`).

**Cost to change.** A newer version is the five lines of `pin.env`; the tests then name each text that has the old one. A
person with an older SolidCraft keeps the plugin version that is installed, and gets the next one after an update of SolidCraft.
To support an older version again, a plugin gets its own constant and a CI lane on that version.
