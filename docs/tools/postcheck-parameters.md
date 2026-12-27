# Post checker: numbered and named parameters

On LinuxCNC and PathPilot a program can keep values in parameters: `#5` by number, `#<width>` by name.
A name that has no value stops the control in the middle of a job. `camcraft-postcheck` now finds
this before the program runs. CamCraftLabs#663; the decision is in
[663-parameters.md](../decisions/663-parameters.md).

| Reported | LinuxCNC (Documentation 2.9.7) | PathPilot (Tormach pages) |
|---|---|---|
| a local name (`#<width>`) that is read, and no line above gives it a value | error, p. 914 | error, Programming - 1100MX, p. 23 |
| a value for a read-only name (`#<_metric> = 1`) | error, p. 911 | warning, Macro Programming, pp. 1 and 2 |
| a value for an entry of the INI file (`#<_ini[section]name> = 1`) | error, p. 918 | not covered |
| `EXISTS` with a number or an expression (`EXISTS[#5]`) | error, p. 920 | not covered |
| a parameter number below 1 or above 5602 | error, p. 912 | not covered: the pages do not agree about the last number |

How the names are read:

- `#<Wide Cut>` and `#<widecut>` are one name.
- A line reads all its values before it gives new ones: `#<n> = [#<n> + 1]` needs a value for `#<n>` above it.
- A name with no `_` in front belongs to its subroutine or to the main program. A subroutine does not see
  the names of its caller, and its own names are gone when it returns.
- Each name is reported once in the main program and once in each subroutine, at its first read.

Haas and FANUC have macro variables of another kind: not covered.

## What it does not see

- **Global names** (`#<_width>`) with no value. An earlier program, the MDI line or the machine can set them.
- **Numbered parameters** with no value: the control reads 0.
- **A name that only one branch sets.** It counts as set below the branch.
- **A name in a loop that a line further down in the loop sets.** It can be for the next pass, so it is not reported.
- **A name that the program asks for with `EXISTS`**, in that subroutine or main program.
- **A subroutine that no line of the file calls.** A remapped code can set its names.
- **An index from an expression** (`#[#5 + 6000]`).
- **The read-only numbers** (`#5420`): the facts do not say which numbers LinuxCNC refuses.
- **On PathPilot**, a read-only name that Tormach's page does not list.

The report lists under "not checked":

- the first line with a parameter below an M word from an expression (`M#1`) or an `M99`, or from a subroutine that is defined inside another one;
- an O-word that cannot be followed: no parameter of the file is checked then;
- the first `M98`, when a name is read with no value: no fact says which names its subprogram sees.

Text below the end of the program is not read, except a subroutine there.

The values are not calculated: a line with a parameter is still listed as not evaluated.

## Compare with rs274

```sh
cd harness/postcheck-rs274/parameters
sh ../run.sh . list.txt out/parameters-1 linuxcnc -
```

These are our own programs: each `fault-*` has one error, the others have none. It needs Docker; the
`postcheck_lane` job of CI runs it.
