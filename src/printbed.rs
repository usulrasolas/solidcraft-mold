//! Print check: whether each finished piece of a mold fits a 3D printer, and how to lay it: as
//! modeled, turned on the bed, or on its side. The run measures and changes nothing.
//!
//! Trying the turns and then the sides follows Mould Maker by Mot
//! (<https://github.com/Mechmoth/solidcraft-mould-maker>), which does it for the ring sectors it
//! makes; here it is any piece, by the outline of its own triangles.
//!
//! [`lay`] and what is under it make no host calls: tested natively.

use crate::casting::{num, positive};
use crate::craft::plugin::types::PluginError;
use crate::host::{self, run, step};
use crate::invalid;
use crate::mesh::Mesh;
use crate::plan::round;
use serde_json::{Value, json};

/// The build volume the dialog starts with, mm: a common small printer's. Our choice.
pub const PRINTER: [f64; 3] = [220.0, 220.0, 250.0];

/// Kept clear inside each edge of the bed, mm, for a skirt or a brim. Our choice.
pub const EDGE: f64 = 2.0;

/// The most pieces in a run: one that needs its triangles read takes two host calls more.
const MAX_PIECES: usize = 48;

/// Sizes this close to the bed's count as fitting, mm.
const EPS: f64 = 1e-6;

/// The room on the printer a piece may take: the bed less its edges, and the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// How a piece lies on the bed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lie {
    pub down: Down,
    /// Turned on the bed, degrees, counterclockwise from above.
    pub turn: f64,
}

/// What of the piece is on the bed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Down {
    /// Its -Z side, as modeled.
    Modeled,
    /// The side at the low (`false`) or high (`true`) end of an axis (0 for X, 1 for Y), and
    /// whether it has a flat face there to rest on (not known without triangles).
    Side(usize, bool, Option<bool>),
}

/// A piece as the check needs it.
pub struct Piece<'a> {
    /// Its size along X, Y and Z.
    pub size: [f64; 3],
    /// Its triangles, or none when only the size is known.
    pub mesh: Option<&'a Mesh>,
    /// How far a curved face can stand off the triangles, mm.
    pub sag: f64,
}

/// How far the piece is over the room, mm, at its worst: 0 or less fits.
fn over(across: (f64, f64), tall: f64, room: Room) -> f64 {
    (across.0 - room.x).max(across.1 - room.y).max(tall - room.z)
}

/// The axis that points up, and the two along the bed's x and y, right-handed. As modeled they are
/// the design's own.
fn axes(down: Down) -> (usize, usize, usize) {
    match down {
        Down::Modeled => (2, 0, 1),
        Down::Side(up, false, _) => (up, (up + 1) % 3, (up + 2) % 3),
        Down::Side(up, true, _) => (up, (up + 2) % 3, (up + 1) % 3),
    }
}

/// Whether a flat face on a side is enough to print on: a tenth of the outline or more. A round
/// side's lowest facet is less.
const REST_SHARE: f64 = 0.1;

fn rests(mesh: &Mesh, up: usize, high: bool) -> bool {
    let (a, b) = mesh.bounds();
    let end = if high { b[up] } else { a[up] };
    let (i, j) = ((up + 1) % 3, (up + 2) % 3);
    let flat: f64 = mesh
        .triangles
        .iter()
        .map(|t| t.map(|k| mesh.points[k]))
        .filter(|t| t.iter().all(|p| (p[up] - end).abs() < 0.01))
        .map(|[p, q, r]| ((q[i] - p[i]) * (r[j] - p[j]) - (q[j] - p[j]) * (r[i] - p[i])).abs() / 2.0)
        .sum();
    let h = hull(mesh.points.iter().map(|p| (p[i], p[j])).collect());
    let outline: f64 = (0..h.len()).map(|k| (h[k], h[(k + 1) % h.len()])).map(|(p, q)| p.0 * q.1 - p.1 * q.0).sum::<f64>().abs() / 2.0;
    flat >= REST_SHARE * outline
}

/// The ways up to try, best first: as modeled, on a flat side, then on any side.
fn ways(mesh: Option<&Mesh>) -> Vec<Down> {
    let mut ways = vec![Down::Modeled];
    let Some(mesh) = mesh else {
        ways.extend([0, 1].map(|up| Down::Side(up, false, None)));
        return ways;
    };
    for up in [0, 1] {
        ways.extend([false, true].into_iter().filter(|&high| rests(mesh, up, high)).map(|high| Down::Side(up, high, Some(true))));
    }
    ways.extend([0, 1].map(|up| Down::Side(up, false, Some(false))));
    ways
}

/// The convex hull of points on the bed (Andrew's monotone chain).
fn hull(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let turn = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let chain = |points: &mut dyn Iterator<Item = (f64, f64)>| {
        let mut c: Vec<(f64, f64)> = Vec::new();
        for q in points {
            while c.len() >= 2 && turn(c[c.len() - 2], c[c.len() - 1], q) <= 0.0 {
                c.pop();
            }
            c.push(q);
        }
        c.pop();
        c
    };
    let mut h = chain(&mut p.iter().copied());
    h.extend(chain(&mut p.iter().rev().copied()));
    h
}

/// How far an outline reaches across the bed's x and y, turned by `deg`.
fn turned(outline: &[(f64, f64)], deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    let (mut x, mut y) = ((f64::MAX, f64::MIN), (f64::MAX, f64::MIN));
    for &(u, v) in outline {
        let (a, b) = (u * c - v * s, u * s + v * c);
        x = (x.0.min(a), x.1.max(a));
        y = (y.0.min(b), y.1.max(b));
    }
    (x.1 - x.0, y.1 - y.0)
}

/// How to turn an outline on the bed so a piece `tall` over it fits, degrees, or how far over the
/// printer it is, mm, turned the best way. The outline is a hull ([`hull`]), and a curved edge can stand
/// off it by `sag`.
fn stand(outline: &[(f64, f64)], sag: f64, tall: f64, room: Room) -> Result<f64, f64> {
    // Ranked by the bed alone: the height is the same whichever way it is turned.
    let bed = |deg: f64| {
        let (w, d) = turned(outline, deg);
        (w + 2.0 * sag - room.x).max(d + 2.0 * sag - room.y)
    };
    let roomiest = |degrees: &mut dyn Iterator<Item = f64>| {
        degrees.map(|d| (bed(d), d)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or((f64::INFINITY, 0.0), |(o, d)| (o.max(tall - room.z), d))
    };
    // Whole degrees, which are easy to type into a slicer.
    let (o, turn) = roomiest(&mut (0..180).map(f64::from));
    if o <= EPS {
        return Ok(turn);
    }
    // A tight fit can lie between two of them.
    let (o, turn) = roomiest(&mut (-9..10).map(|k| turn + f64::from(k) / 10.0));
    if o <= EPS { Ok(turn) } else { Err(o) }
}

/// How far a piece that has to print as modeled is over the printer, mm (0 when it fits), from points
/// across the bed whose hull is its outline.
pub fn over_upright(points: Vec<(f64, f64)>, tall: f64, room: Room) -> f64 {
    stand(&hull(points), 0.0, tall, room).err().unwrap_or(0.0)
}

/// How the piece fits with the fewest changes: as modeled, turned on the bed, then on its side,
/// straight before aslant. Or how far over the printer it is, mm, laid the best way tried.
///
/// Leaning a piece between the bed and upright is not tried: it would print on an edge.
pub fn lay(piece: &Piece, room: Room) -> Result<Lie, f64> {
    let mut least = f64::INFINITY;
    for down in ways(piece.mesh) {
        let (up, i, j) = axes(down);
        let (u, v, tall) = (piece.size[i], piece.size[j], piece.size[up]);
        for (turn, size) in [(0.0, (u, v)), (90.0, (v, u))] {
            let o = over(size, tall, room);
            if o <= EPS {
                return Ok(Lie { down, turn });
            }
            least = least.min(o);
        }
        let Some(mesh) = piece.mesh else { continue };
        let outline = hull(mesh.points.iter().map(|p| (p[i], p[j])).collect());
        match stand(&outline, piece.sag, tall, room) {
            Ok(turn) => return Ok(Lie { down, turn }),
            Err(o) => least = least.min(o),
        }
    }
    Err(least)
}

/// How to lay a piece, in words.
fn words(lie: Lie) -> String {
    let mut said = match lie.down {
        Down::Modeled => "as modeled".to_string(),
        Down::Side(up, high, _) => format!("on its {}{} side", if high { "+" } else { "-" }, ["X", "Y", "Z"][up]),
    };
    if lie.turn != 0.0 {
        said += &format!(", turned {}°", round(lie.turn));
    }
    if matches!(lie.down, Down::Side(_, _, Some(false))) {
        said += ", on supports (no flat face there)";
    }
    said
}

#[derive(Clone, Debug)]
pub struct Options {
    pub bodies: Vec<String>,
    /// The printer's build volume.
    pub printer: [f64; 3],
    pub edge: f64,
}

impl Options {
    pub fn read(p: &Value) -> Result<Self, PluginError> {
        let mut bodies: Vec<String> = Vec::new();
        for b in host::picked_bodies(p, "bodies")? {
            if !bodies.contains(&b) {
                bodies.push(b);
            }
        }
        if bodies.len() > MAX_PIECES {
            return Err(invalid("bodies", format!("{} pieces: pick at most {MAX_PIECES} a run", bodies.len())));
        }
        let printer = [
            positive(p, "printer_width", PRINTER[0])?,
            positive(p, "printer_depth", PRINTER[1])?,
            positive(p, "printer_height", PRINTER[2])?,
        ];
        let edge = num(p, "edge", EDGE);
        if !(edge.is_finite() && edge >= 0.0) {
            return Err(invalid("edge", "give 0 mm or more"));
        }
        if 2.0 * edge >= printer[0].min(printer[1]) {
            return Err(invalid("edge", "the edges leave nothing of the bed: make this smaller"));
        }
        Ok(Options { bodies, printer, edge })
    }

    fn room(&self) -> Room {
        Room { x: self.printer[0] - 2.0 * self.edge, y: self.printer[1] - 2.0 * self.edge, z: self.printer[2] }
    }
}

/// The pieces to check: those picked, else the design's only body.
fn pieces(picked: &[String]) -> Result<Vec<String>, PluginError> {
    if !picked.is_empty() {
        return Ok(picked.to_vec());
    }
    let names = host::names()?;
    match names.len() {
        0 => Err(PluginError::Unsupported("the design has no body to check".into())),
        1 => Ok(names),
        n => Err(invalid("bodies", format!("the design has {n} bodies: pick the pieces you will print"))),
    }
}

pub fn make(o: &Options) -> Result<Value, PluginError> {
    let names = pieces(&o.bodies)?;
    step(0.0, "Measuring the pieces")?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let measured = run("inspect.measure", json!({"bodies": refs}))?;
    let boxes = host::boxes_in(&measured, &refs)?;
    let room = o.room();
    // Where the components stand, asked once and only for a piece in one.
    let mut placed: Option<Value> = None;
    let mut rows = Vec::new();
    let mut too_big: Vec<String> = Vec::new();
    let mut by_box: Vec<String> = Vec::new();
    let mut propped: Vec<String> = Vec::new();
    for (name, (min, max)) in names.iter().zip(boxes) {
        let size = [0, 1, 2].map(|i| max[i] - min[i]);
        let straight = lay(&Piece { size, mesh: None, sag: 0.0 }, room);
        // The outline is only needed when the piece doesn't fit straight as modeled.
        let found = if matches!(straight, Ok(Lie { down: Down::Modeled, .. })) {
            straight
        } else {
            let place = |component| {
                if placed.is_none() {
                    placed = Some(run("component.list", json!({}))?);
                }
                placed
                    .as_ref()
                    .and_then(|list| host::placement_in(list, component))
                    .ok_or_else(|| PluginError::Unsupported(format!("SolidCraft did not say where component {component} is")))
            };
            match host::part_mesh_by(name, min, max, place) {
                Ok(mesh) => {
                    let faces = measured["bodies"].as_array().into_iter().flatten().find(|b| b["name"] == **name).and_then(|b| b["faces"].as_u64());
                    let sag = host::mesh_tolerance(faces.unwrap_or(host::MESH_LIMIT), size.into_iter().fold(0.0, f64::max));
                    lay(&Piece { size, mesh: Some(&mesh), sag }, room)
                }
                // Too many faces to read, or a component it can't place: its box still says a lot.
                Err(PluginError::Unsupported(_)) => {
                    by_box.push(name.clone());
                    straight
                }
                Err(e) => return Err(e),
            }
        };
        let mut row = json!({"name": name, "size_mm": size.map(round), "fits": found.is_ok()});
        match found {
            Ok(lie) => {
                row["lay"] = json!(words(lie));
                if matches!(lie.down, Down::Side(_, _, Some(false))) {
                    propped.push(format!("`{name}`"));
                }
            }
            Err(over) => {
                row["over_mm"] = json!(round(over));
                too_big.push(format!("`{name}` (over by {} mm)", round(over)));
            }
        }
        rows.push(row);
    }
    let n = names.len();
    let printer = o.printer.map(round);
    let on = format!("a {} x {} x {} mm printer", printer[0], printer[1], printer[2]);
    let summary = match (too_big.len(), n) {
        (0, 1) => format!("`{}` fits {on}: {}.", names[0], rows[0]["lay"].as_str().unwrap_or("")),
        (0, _) => format!("All {n} pieces fit {on}."),
        (k, _) => format!("{k} of {n} {} not fit {on}: {}.", if k == 1 { "does" } else { "do" }, too_big.join(", ")),
    };
    let mut notes = Vec::new();
    if !propped.is_empty() {
        notes.push(format!("Fits only on a side with no flat face to rest on, so it prints on supports: {}.", propped.join(", ")));
    }
    if !by_box.is_empty() {
        let named: Vec<String> = by_box.iter().map(|b| format!("`{b}`")).collect();
        notes.push(format!("Checked by its outer box only, so turning it aslant was not tried: {}.", named.join(", ")));
    }
    Ok(json!({
        "summary": summary,
        "printer_mm": printer,
        "edge_mm": round(o.edge),
        "pieces": rows,
        "notes": notes,
        "host_calls": host::calls(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::cuboid;

    const ROOM: Room = Room { x: 300.0, y: 300.0, z: 300.0 };

    const MODELED: Down = Down::Modeled;

    fn boxed(size: [f64; 3], room: Room) -> Result<Lie, f64> {
        lay(&Piece { size, mesh: Some(&cuboid([0.0; 3], size)), sag: 0.0 }, room)
    }

    /// A sector of a ring, `span` degrees round Z, starting on X.
    fn sector(r1: f64, r2: f64, span: f64, h: f64) -> (Mesh, [f64; 3]) {
        let mut p = Vec::new();
        for k in 0..=64 {
            let (s, c) = (span * k as f64 / 64.0).to_radians().sin_cos();
            for r in [r1, r2] {
                p.extend([[r * c, r * s, 0.0], [r * c, r * s, h]]);
            }
        }
        let size = [0, 1, 2].map(|i| p.iter().map(|q| q[i]).fold(f64::MIN, f64::max) - p.iter().map(|q| q[i]).fold(f64::MAX, f64::min));
        (Mesh { points: p, triangles: Vec::new(), shift: [0.0; 3] }, size)
    }

    #[test]
    fn a_piece_that_fits_is_left_as_modeled() {
        assert_eq!(boxed([300.0, 300.0, 300.0], ROOM), Ok(Lie { down: MODELED, turn: 0.0 }));
    }

    #[test]
    fn an_oblong_bed_takes_a_piece_turned_a_quarter() {
        let room = Room { x: 200.0, y: 300.0, z: 100.0 };
        assert_eq!(boxed([290.0, 190.0, 50.0], room), Ok(Lie { down: MODELED, turn: 90.0 }));
    }

    #[test]
    fn a_long_bar_goes_corner_to_corner() {
        // At 45 degrees a 380 x 20 bar takes (380 + 20) / √2 = 282.8 mm each way.
        assert_eq!(boxed([380.0, 20.0, 20.0], ROOM), Ok(Lie { down: MODELED, turn: 45.0 }));
        // 410 x 20 takes 304.1: over by 4.1, whichever way it lies.
        let over = boxed([410.0, 20.0, 20.0], ROOM).unwrap_err();
        assert!((over - (430.0 / 2f64.sqrt() - 300.0)).abs() < 1e-9, "{over}");
    }

    #[test]
    fn a_tall_piece_is_still_turned_the_roomiest_way() {
        // Its height leaves 1 mm, and its turn much more: not the first turn that leaves 1 mm.
        assert_eq!(boxed([320.0, 20.0, 299.0], ROOM), Ok(Lie { down: MODELED, turn: 45.0 }));
    }

    #[test]
    fn a_tall_plate_goes_on_its_side() {
        assert_eq!(boxed([20.0, 200.0, 290.0], Room { x: 300.0, y: 300.0, z: 100.0 }), Ok(Lie { down: Down::Side(0, false, Some(true)), turn: 0.0 }));
        assert_eq!(boxed([200.0, 20.0, 290.0], Room { x: 300.0, y: 300.0, z: 100.0 }), Ok(Lie { down: Down::Side(1, false, Some(true)), turn: 0.0 }));
    }

    #[test]
    fn a_piece_too_big_says_by_how_much() {
        let over = boxed([400.0, 400.0, 400.0], ROOM).unwrap_err();
        assert!((over - 100.0).abs() < 1e-9, "{over}");
    }

    #[test]
    fn a_ring_sector_fits_by_its_outline_where_its_box_does_not() {
        // Mould Maker's case: a 45 degree wedge, 310 mm out.
        let (mesh, size) = sector(0.0, 310.0, 45.0, 245.0);
        assert!(lay(&Piece { size, mesh: None, sag: 0.0 }, ROOM).is_err());
        let lie = lay(&Piece { size, mesh: Some(&mesh), sag: 0.0 }, ROOM).unwrap();
        assert!(lie.down == MODELED && lie.turn > 0.0, "{lie:?}");
        let (mesh, size) = sector(0.0, 420.0, 45.0, 245.0);
        assert!(lay(&Piece { size, mesh: Some(&mesh), sag: 0.0 }, ROOM).is_err());
    }

    #[test]
    fn a_way_between_whole_degrees_is_found() {
        // A sliver half a millimeter shorter than the diagonal of an oblong bed, which runs at atan(200 / 300)
        // = 33.69 degrees.
        let room = Room { x: 300.0, y: 200.0, z: 50.0 };
        let long = 300f64.hypot(200.0) - 0.5;
        let lie = boxed([long, 0.001, 10.0], room).unwrap();
        assert!(lie.down == MODELED && lie.turn.fract() != 0.0 && (lie.turn - 33.69).abs() < 0.1, "{lie:?}");
    }

    #[test]
    fn a_curved_face_gets_its_sag() {
        let size = [380.0, 20.0, 20.0];
        let mesh = cuboid([0.0; 3], size);
        // 282.8 mm each way, and 300 to put it in: 8.5 on each side still fits, 9 does not.
        assert!(lay(&Piece { size, mesh: Some(&mesh), sag: 8.5 }, ROOM).is_ok());
        assert!(lay(&Piece { size, mesh: Some(&mesh), sag: 9.0 }, ROOM).is_err());
    }

    #[test]
    fn the_edge_comes_off_both_sides_of_the_bed_and_not_the_height() {
        let o = Options::read(&json!({"printer_width": 300, "printer_depth": 200, "printer_height": 100, "edge": 5})).unwrap();
        assert_eq!(o.room(), Room { x: 290.0, y: 190.0, z: 100.0 });
        assert!(Options::read(&json!({"edge": 110})).is_err());
        assert!(Options::read(&json!({"edge": -1})).is_err());
        assert!(Options::read(&json!({"printer_height": 0})).is_err());
    }

    #[test]
    fn a_body_picked_twice_is_checked_once_and_the_most_pieces_stay_in_the_calls() {
        assert_eq!(Options::read(&json!({"bodies": ["A", "B", "A"]})).unwrap().bodies, ["A", "B"]);
        let many: Vec<String> = (0..=MAX_PIECES).map(|k| format!("P{k}")).collect();
        assert!(Options::read(&json!({"bodies": many})).is_err());
        // The progress step, the measuring, where the components are, and two calls a piece.
        assert!(3 + 2 * MAX_PIECES <= host::MAX_CALLS);
    }

    #[test]
    fn the_way_to_lay_it_in_words() {
        assert_eq!(words(Lie { down: MODELED, turn: 0.0 }), "as modeled");
        assert_eq!(words(Lie { down: MODELED, turn: 45.0 }), "as modeled, turned 45°");
        assert_eq!(words(Lie { down: Down::Side(0, false, Some(true)), turn: 90.0 }), "on its -X side, turned 90°");
        assert_eq!(words(Lie { down: Down::Side(1, true, None), turn: 0.0 }), "on its +Y side");
        assert_eq!(words(Lie { down: Down::Side(0, false, Some(false)), turn: 0.0 }), "on its -X side, on supports (no flat face there)");
    }

    #[test]
    fn a_side_is_laid_on_its_flat_end_and_a_round_one_says_it_needs_supports() {
        // A half disc 290 across and 145 deep, 20 thick, standing on its cut: flat at -Y only.
        let (n, r) = (90, 145.0);
        let rim: Vec<[f64; 2]> = (0..=n).map(|k| (180.0 * k as f64 / n as f64).to_radians().sin_cos()).map(|(s, c)| [r * c, r * s]).collect();
        let mesh = |turned: f64| {
            let points: Vec<[f64; 3]> = [0.0, 20.0].iter().flat_map(|z| rim.iter().map(move |p| [p[0], turned * p[1], *z])).collect();
            let mut triangles = Vec::new();
            for k in 0..=n {
                let next = (k + 1) % (n + 1);
                triangles.extend([[k, next, n + 1 + k], [next, n + 1 + next, n + 1 + k]]);
            }
            Mesh { points, triangles, shift: [0.0; 3] }
        };
        let room = Room { x: 300.0, y: 100.0, z: 300.0 };
        let size = [290.0, 145.0, 20.0];
        let lie = |m: &Mesh, room| lay(&Piece { size, mesh: Some(m), sag: 0.0 }, room).unwrap().down;
        assert_eq!(lie(&mesh(1.0), room), Down::Side(1, false, Some(true)));
        assert_eq!(lie(&mesh(-1.0), room), Down::Side(1, true, Some(true)));
        // Too long for the bed, it can only stand on its round end.
        assert_eq!(lie(&mesh(1.0), Room { x: 150.0, y: 100.0, z: 300.0 }), Down::Side(0, false, Some(false)));
    }
}
