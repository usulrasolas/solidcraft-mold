# Bolts, bases, rods and the rest: where else they fit

Print Check, Round Mold and Bolts & Base came out of the
[Mould Maker](https://github.com/Mechmoth/solidcraft-mould-maker) work. Most of what is in them is not tied to
one kind of mold. This page lists each feature, what it is good for with every MoldCraft tool, and which
code to reuse.

**How to read the marks**

- **Works**: run on a sample mold from that tool. With bolts and bases, the pieces were then taken apart in steps,
  with no overlap and every bolt hole in line. Nothing here has been printed or poured yet.
- **Needs code**: a sensible use that no tool does today.
- **No**: refused, or it runs but is no use. The reason is given.

## The features

| Feature | What it does | Use it now with |
|---|---|---|
| Lugs and bolts | Pairs of lugs across a flat parting, spread along two sides, only where the wall is whole. Sloped backs, so a half prints with its parting face up. | Bolts & Base |
| Base plate | A plate with a rim that the mold's foot sits in; bolts to the halves, heads sunk. One end or both. | Bolts & Base |
| Sealing ridge | A ridge on the base in a groove in the mold, round the silicone. | Bolts & Base |
| Rod holes | A hole through the mold in line with each plain round hole straight through the part. | Bolts & Base |
| Bolt list | How many bolts, and the length that takes two washers and a nut. | Bolts & Base, Round Mold |
| Printer fit | Whether a piece fits a printer: as modeled, turned, or on its side. | Print Check |
| Sectors | Cuts a mold round an axis into the fewest pieces that fit the printer and come off the part. | Round Mold |
| Dowel holes | Holes that line pieces up, beside the bolts that hold them. | Round Mold |

## At a glance

| Tool | Lugs and bolts | Base plate | Rod holes | Printer fit |
|---|---|---|---|---|
| Silicone Mold | **Works** | **Works**, with the ridge | **Works** | **Works** |
| Casting Mold | **Works** | **Works** | **Works** | **Works** |
| Silicone Box, split in two | **Works** | **Works**, little need | **Works** | **Works** |
| Sand Core's box | **Works** | **Works**, under the closed end | No | **Works** |
| Blow Mold | **Works**, has its own | **Works**, as a stand | No | **Works** |
| Injection Mold | No | No | No | **Works** |
| Shell Mold | No, has its own | No | Needs code | **Works** |
| Support Shell, split | No, has its own | No, has a foot | No | **Works** |
| Round Mold | No, has its own | No, has a plate | Needs code | Built in |
| Modular Box | No, it snaps together | Needs code | Needs code | No, a bought kit |
| Vacuum Form | No, one piece | No | No | **Works** |
| Sand Frames | No, wood | Needs code | No | No, wood |

Pour & Vents and Color Amounts make no mold of their own. Cut pour holes and vents **before** running Bolts & Base:
it keeps lugs and rods off them. It can't keep them off holes cut later.

## Use cases, tool by tool

### Silicone Mold

Its halves are held by keys alone, so this is the main use.

- **Bolt the halves** for the pour: silicone finds any gap.
- **A base under an exposed side**, with the ridge and a bead of plasticine, instead of taping it to a board.
- **Bases on both ends** for a mold you turn over: pour the silicone on one, cast on the other.
- **Rods through the part's holes** hold the part in place in the silicone, and form the holes in the casting.
  They also replace thin silicone pins, which bend.

### Casting Mold

It has a bolt hole in each corner already. Two uses go further:

- **A thinner wall.** The corner holes are drilled through the wall, so they need at least 6.4 mm of it. With
  **Bolts** and **Registration keys** off in Casting Mold, and lugs from Bolts & Base, a 4 mm wall works. The lugs don't line
  the halves up as keys do: check the joint before you tighten.
- **A long mold.** Corner bolts leave the middle of a long side free to open; lugs go along it.
- **Steel core pins.** A round hole in the part is a printed pin in the mold, which is weak when it is thin. Pick the
  part under **Part, for rods**, and the pin is cut out for a steel rod. Pull the rod before you open the mold.
- **A base** keeps a mold with a narrow foot upright while it cures.

### Silicone Box

Split in two, it has nothing to hold its halves together: until now you tape or clamp it.

- **Bolt the halves**: pick `Pour box` and `Pour box (1)`. The lugs stand on the default 2.5 mm wall.
- **A rod through the part's hole** holds a part that would float or shift.
- A base is only a stand here, as the box has a floor.

### Sand Core

- **A base under the box's closed end** (**Base under** -X) stands the long, narrow box up while you pack sand in from
  the open end. Pick `Core box top` and `Core box bottom`. With a vent, the base covers the rod's hole at that end,
  so the rod stands on the base.
- **Lugs** on a long box, between its corner bolts, against the push of rammed sand.
- No rods: the box has its own hole for one, and the part isn't in the box.

### Blow Mold

- It runs, but its own bolts do the job. Use it for a printed trial mold; lugs only get in the way on a metal
  mold in a machine.
- **A base** is a stand for a trial. The neck has to stay open.

### Injection Mold

- **Printer fit**, for printed inserts.
- **No lugs or base.** They can be made, but the press holds the mold shut, not bolts, and lugs stop the inserts from
  sitting in a holder or mold base.
- **No rod holes.** Nothing here checks a pin against injection pressure.

### Shell Mold

- It bolts through its flange, and Bolts & Base refuses it: its sides are too low for a lug.
- A base is made but useless: the shell's dome holds the flange up out of the rim.
- **Needs code: a seal in the flange.** Only the bolts close the joint while the resin runs round it. The ridge and groove would go round
  the flange, inside the bolts.
- **Needs code: rods** through a hollow part's holes.

### Support Shell

- Split shells have bolt ears of their own, and a foot. Nothing to add but **printer fit**.

### Round Mold

- It has bolts, dowels, a plate and the printer check built in. Bolts & Base refuses its round outside.
- **Needs code: a rod for a drain hole.** A planter's drain is formed by a thin pin on the plug today.
- **Needs code: the ridge between two plate pieces**, which are only pressed together.

### Modular Box

- **Needs code: a base with the ridge.** The kit has no bottom, and the tool says to seal it with tape or a board. A printed
  base with a rim for the kit's walls would fix that. Its walls are four bodies, not two halves, so Bolts & Base
  can't read it.

### Vacuum Form and Sand Frames

- **Vacuum Form**: check a plug with Print Check. **Needs code: splitting** a plug that is too big.
- **Sand Frames** are cut from boards, so printed lugs don't suit them. Metal can lift the cope: clamp or
  weight it, as that tool says. **Needs code: a bottom board** cut to the drag's size.

## What Silicone Mold has that other tools could use

Silicone Mold has the most features of any tool here. These are the ones that aren't about silicone. None of the uses
below exists yet, except where it says so.

| Feature | What it does there | Where else it would help |
|---|---|---|
| Doors and loose inserts | A separate piece where a half would lock on the part | **Casting Mold** and **Shell Mold**, which only report the undercut |
| Secondary parting | A second plane cuts the halves into more pieces | **Casting Mold**, and any mold too big for the printer |
| Exposed face, floor and open top | One side of the part left open, with a floor under it if you like | **Casting Mold**, for tiles and plaques poured open. Round Mold does this for round parts |
| Lid that fits the opening | Closes an open mold after the pour | **Silicone Box** |
| Stacked outlines | Grows a part that SolidCraft's own offset refuses | **Shell Mold**, which stops with a raw error on such parts |
| Pour from any side | Six sides, whichever way the mold opens | **Casting Mold**. Pour & Vents does it today, on a finished mold |
| Picked pour and vent points | A hole where you click | **Casting Mold**. Pour & Vents does it today |
| Keys left out where they won't fit | Checks for solid wall before it places each key | Any tool with keys, once it has doors or ports near them |
| Finger notch | A bite in the edge, to lift a tight piece out | **Bolts & Base**'s plates, **Round Mold**'s plate |
| Notes on separate pieces | Names each piece that no pour hole or vent reaches | **Casting Mold**, for a part that cuts its cavity in two |

Pegs, backing inserts and the changes in silicone thickness are for silicone only.

Casting Mold has one to give back: it is the only tool that takes a **mesh** as the part.

The functions behind these, and every other module's, are listed and marked in #98.

## For the code: what to reuse

The functions in the first table make no host calls and have unit tests.

| Code | Gives | To reuse it |
|---|---|---|
| `printbed::lay` | How a piece fits a printer | Ready |
| `printbed::over_upright` | How far a piece that must print upright is over the printer, before it is made | Ready |
| `round_mold::clearance`, `bolt_length` | A bolt's hole, and the length to buy | Move to `features.rs` with the other bolts |
| `round_mold::Faces` | What of a part holds a mold piece that leaves in sectors | For parts round an axis only |
| `round_mold::profile`, `bands` | A radius inside a round part's wall. **Adapted from Mould Maker**: keep `THIRD_PARTY_NOTICES.md` with it | Ready |
| `bolts_base::seam` | Where two halves part, whichever has the keys | Ready |
| `bolts_base::Side::whole` | Whether a side has wall behind it all over a rectangle | Ready |
| `bolts_base::places` | Even spacing that steps aside for obstacles | Ready |
| `bolts_base::rods` | The holes of a part that can take a rod | Ready |
| `host::placement_in` | Where a component stands, for a tool that only reads | Ready |

These make host calls and are private to their file for now:

| Code | Makes | To reuse it |
|---|---|---|
| `bolts_base::lug_body` | One lug with its sloped back, 2 to 4 calls | Make it public; it takes any two axes |
| `bolts_base::band` | A ridge or a groove round a rectangle, 3 calls | A round or free outline needs a version of its own |
| `round_mold::split` | A body in an even number of sectors, one call a piece | Make it public; the planes must share an axis |

The three new tools also copy some code that MoldCraft had. Fold these in when #98 settles which version stays:

| New code | Does the job of |
|---|---|
| `printbed::hull` | `outline::convex_hull`, `modular::hull` |
| `round_mold::Seat` | `pourbox::Frame3` |
| `bolts_base::flat_at`, and the sum in `printbed::rests` | Each other |
| `round_mold::whole` | The loose-piece checks in `injection` and `vacuum` |
| `bolts_base::join` and `cut` | `host::cut`, and a join beside it |

Two rules that cost time to find, for anyone building on these:

- **Make the holes and flanges before the splits.** One drilled block, then cut, needs no copy, pattern or join a
  piece, and the holes line up by themselves.
- **Cut all the holes at once.** One by one, each cut is slower than the last: a 16-sector mold took 15 s that way and
  9 s with one cut, on the same computer.

## What to do next

In order of use for the work:

1. **Bolt lengths in the other tools' replies.** Casting, blow, shell, support shell and sand core give a hole's size or
   count and leave the length to the user. `bolt_length` is written.
2. **A base for the Modular Box**, which has no bottom today.
3. **A seal in the Shell Mold's flange.**
4. **The printer's size in the tools that make big pieces**, starting with Casting Mold, and then splitting them.
5. **A rod for the Round Mold's drain hole.**

Related issues: #98 (one tested version of each shared method), #8 (one guided tool, whose job sheet wants the bolt, rod and print lists), #20 (splitting
`silicone_mold.rs`: put shared code in files of its own), #92 (keep test designs readable by 0.68.0).

## Keeping this page true

The pairings people are most likely to use have a case in `tests/bolts-base-*.json`: silicone mold, casting mold with
a thin wall and with a steel core pin, pour box, and core box. If one changes, change this page. The others were run
once, on 2026-12-24, on one sample mold each.
