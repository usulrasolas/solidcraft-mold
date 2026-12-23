//! The silicone layer without the kernel's offset, for parts the offset refuses (a part made from a
//! mesh, or with curves tighter than the layer).
//!
//! The layer is the part grown by `r` in every direction. It is built from the part's triangles:
//! the part is cut into slabs along w, and for each slab the cells across (u, v) that lie within
//! `r` of the part's material in that slab are found, their outer boundary traced and simplified
//! to a polygon. Each polygon is extruded over its slab, and the slabs, which overlap a little,
//! are joined. The result is a stack of thin steps rather than a smooth skin, but it is never
//! off from `r` by more than a grid cell (about r/8, at least 0.3 mm) and it does not depend on the
//! part's faces being clean.
//!
//! Holes through the part are filled: only the outer boundary of each slab is kept.
//!
//! For a smoother layer, [`smooth_sections`] samples the single star-shaped loop of each slab at
//! equal angles round the part's middle and gives sections for lofts between neighbouring slabs;
//! `silicone_mold::grown_by_outline` joins those two-section lofts into the layer.

use crate::mesh::{Columns, Mesh};
use crate::plan::Bounds;
use std::collections::HashMap;

/// One slab of the grown part: from `w0` to `w1`, its outer outlines (u, v), counter-clockwise.
#[derive(Clone, Debug)]
pub struct Slab {
    pub w0: f64,
    pub w1: f64,
    pub loops: Vec<Vec<(f64, f64)>>,
}

/// The cell size across (u, v) for the outline grid.
pub fn cell(bounds: &Bounds, r: f64) -> f64 {
    let size = bounds.size(0).max(bounds.size(1));
    (size / 100.0).max(r / 8.0).max(0.3)
}

/// The farthest the grown outline reaches across (u, v) beyond the part's bounds: the sampling
/// reach plus the cell edge.
pub fn extent(bounds: &Bounds, r: f64) -> f64 {
    let c = cell(bounds, r);
    r + 1.2 * c + c
}

/// The grown part in `count` slabs from `r` below the part to `r` above it. `mesh` is in the frame's
/// (u, v, w) coordinates.
pub fn slabs(mesh: &Mesh, bounds: &Bounds, r: f64, count: usize) -> Vec<Slab> {
    // The part is sampled at cell centres, up to a cell inside its surface, and a cell's edge is half
    // a cell from its centre: the reach allows for it, so the layer comes out within a cell of `r`.
    let c = cell(bounds, r);
    let reach = r + 1.2 * c;
    let (u0, v0) = (bounds.min[0] - reach - c, bounds.min[1] - reach - c);
    let nx = ((bounds.size(0) + 2.0 * (reach + c)) / c).ceil() as usize + 1;
    let ny = ((bounds.size(1) + 2.0 * (reach + c)) / c).ceil() as usize + 1;
    let columns = Columns::new(mesh);
    let runs: Vec<Vec<(f64, f64)>> = (0..nx * ny).map(|k| columns.runs(u0 + ((k / ny) as f64 + 0.5) * c, v0 + ((k % ny) as f64 + 0.5) * c)).collect();
    let steps = (reach / c).floor() as i64;
    let mut near: Vec<(i64, i64, f64)> = Vec::new();
    for di in -steps..=steps {
        for dj in -steps..=steps {
            let d2 = ((di * di + dj * dj) as f64) * c * c;
            if d2 <= reach * reach {
                near.push((di, dj, (reach * reach - d2).sqrt()));
            }
        }
    }
    let (w_lo, w_hi) = (bounds.min[2] - r, bounds.max[2] + r);
    let dz = (w_hi - w_lo) / count.max(1) as f64;
    let any_material = runs.iter().any(|r| !r.is_empty());
    (0..count)
        .map(|k| {
            let (z0, z1) = (w_lo + k as f64 * dz, w_lo + (k + 1) as f64 * dz);
            let mut occupied = vec![false; nx * ny];
            if any_material {
                for i in 0..nx as i64 {
                    for j in 0..ny as i64 {
                        occupied[i as usize * ny + j as usize] = near.iter().any(|&(di, dj, h)| {
                            let (a, b) = (i + di, j + dj);
                            a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < ny && runs[a as usize * ny + b as usize].iter().any(|&(lo, hi)| lo <= z1 + h && hi >= z0 - h)
                        });
                    }
                }
            }
            Slab { w0: z0, w1: z1, loops: trace(&occupied, nx, ny, (u0, v0), c) }
        })
        .collect()
}

/// The part's shadow across (u, v), grown by `r` all round, as its outer outlines: the prism
/// method's one-piece layer. A cell is occupied when its column meets the part, or is within
/// `reach` of a column that does; the same grid, reach and trace as [`slabs`], taken over the
/// whole height at once instead of slab by slab. Holes are filled, and the prism runs from `r`
/// below the part to `r` above it, so the layer keeps `r` (within a cell) at the widest silhouette
/// and uses more silicone where the part narrows.
pub fn prism(mesh: &Mesh, bounds: &Bounds, r: f64) -> Vec<Vec<(f64, f64)>> {
    let c = cell(bounds, r);
    let reach = r + 1.2 * c;
    let (u0, v0) = (bounds.min[0] - reach - c, bounds.min[1] - reach - c);
    let nx = ((bounds.size(0) + 2.0 * (reach + c)) / c).ceil() as usize + 1;
    let ny = ((bounds.size(1) + 2.0 * (reach + c)) / c).ceil() as usize + 1;
    let columns = Columns::new(mesh);
    let material: Vec<bool> = (0..nx * ny).map(|k| !columns.runs(u0 + ((k / ny) as f64 + 0.5) * c, v0 + ((k % ny) as f64 + 0.5) * c).is_empty()).collect();
    let steps = (reach / c).floor() as i64;
    let mut near: Vec<(i64, i64)> = Vec::new();
    for di in -steps..=steps {
        for dj in -steps..=steps {
            if ((di * di + dj * dj) as f64) * c * c <= reach * reach {
                near.push((di, dj));
            }
        }
    }
    let mut occupied = vec![false; nx * ny];
    if material.iter().any(|&m| m) {
        for i in 0..nx as i64 {
            for j in 0..ny as i64 {
                occupied[i as usize * ny + j as usize] = near.iter().any(|&(di, dj)| {
                    let (a, b) = (i + di, j + dj);
                    a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < ny && material[a as usize * ny + b as usize]
                });
            }
        }
    }
    trace(&occupied, nx, ny, (u0, v0), c)
}

/// Smooth sections for a lofted layer: the slabs must each have one loop, and every loop is
/// sampled at the same `samples` angles round a centre. Convex loops are sampled round the bounds'
/// middle as before (one shared centre keeps the points paired from slab to slab). Concave loops
/// (a sweep corner, tabs, notches) are sampled round their own area centroid, and when that fails
/// too at equal arc length from the lowest-x vertex: concave shapes no longer rely on the bounds'
/// middle happening to see them. Gives (w, loop) from the bottom of the layer to its top: a cap at
/// each end and one section at the middle of each slab. `None` when the slabs cannot be matched
/// point for point (several loops in a slab), so the caller keeps the steps.
pub fn smooth_sections(slabs: &[Slab], bounds: &Bounds, samples: usize) -> Option<Vec<(f64, Vec<(f64, f64)>)>> {
    if slabs.len() < 3 || samples < 8 || slabs.iter().any(|s| s.loops.len() != 1) {
        return None;
    }
    let centre = (bounds.mid(0), bounds.mid(1));
    let concave = slabs.iter().any(|s| is_concave(&oriented(&s.loops[0])));
    let loops = if !concave {
        resample_around(slabs, centre, samples)
            .or_else(|| resample_centroids(slabs, samples))
            .or_else(|| resample_perimeters(slabs, samples))?
    } else {
        resample_centroids(slabs, samples)
            .or_else(|| resample_perimeters(slabs, samples))?
    };
    let mut out: Vec<(f64, Vec<(f64, f64)>)> = Vec::with_capacity(slabs.len() + 2);
    out.push((slabs[0].w0, loops[0].clone()));
    for (k, s) in slabs.iter().enumerate() {
        out.push(((s.w0 + s.w1) / 2.0, loops[k].clone()));
    }
    out.push((slabs[slabs.len() - 1].w1, loops[loops.len() - 1].clone()));
    Some(out)
}

/// True when the loop is meaningfully concave: its convex hull is larger than the loop by more
/// than 3% of the hull's area. Small staircase steps left by the grid trace on a convex part stay
/// under that, so only real notches, corners and arcs count.
fn is_concave(poly: &[(f64, f64)]) -> bool {
    let hull = convex_hull(poly);
    if hull.len() < 3 {
        return false;
    }
    let hull_area = signed_area(&hull).abs();
    let area = signed_area(poly).abs();
    hull_area > 1e-12 && hull_area - area > 0.03 * hull_area
}

/// Andrew's monotone chain: the convex hull of a set of points, counter-clockwise.
fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12);
    if pts.len() < 3 {
        return pts;
    }
    let mut lower: Vec<(f64, f64)> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 {
            let (a, b) = (lower[lower.len() - 2], lower[lower.len() - 1]);
            if (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) <= 0.0 {
                lower.pop();
            } else {
                break;
            }
        }
        lower.push(p);
    }
    let mut upper: Vec<(f64, f64)> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 {
            let (a, b) = (upper[upper.len() - 2], upper[upper.len() - 1]);
            if (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) <= 0.0 {
                upper.pop();
            } else {
                break;
            }
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// A loop made counter-clockwise.
fn oriented(ring: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut poly = ring.to_vec();
    if signed_area(&poly) < 0.0 {
        poly.reverse();
    }
    poly
}

/// Every slab's single loop resampled around one shared `centre`, or `None` if any ray misses the
/// loop or meets it more than once.
fn resample_around(slabs: &[Slab], centre: (f64, f64), samples: usize) -> Option<Vec<Vec<(f64, f64)>>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::with_capacity(slabs.len());
    for s in slabs {
        out.push(resample_star(&oriented(&s.loops[0]), centre, samples)?);
    }
    Some(out)
}

/// Every slab's single loop resampled around its own area centroid: for concave loops the part's
/// middle lies outside of (a sweep corner).
fn resample_centroids(slabs: &[Slab], samples: usize) -> Option<Vec<Vec<(f64, f64)>>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::with_capacity(slabs.len());
    for s in slabs {
        let poly = oriented(&s.loops[0]);
        let c = area_centroid(&poly)?;
        out.push(resample_star(&poly, c, samples)?);
    }
    Some(out)
}

/// Every slab's single loop resampled at equal arc length from its lowest-x (then lowest-y) vertex,
/// counter-clockwise: the last fallback for loops with notches or tabs that no single centre sees
/// whole. Consecutive loops keep their points in perimeter order.
fn resample_perimeters(slabs: &[Slab], samples: usize) -> Option<Vec<Vec<(f64, f64)>>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::with_capacity(slabs.len());
    for s in slabs {
        let poly = oriented(&s.loops[0]);
        out.push(resample_loop(&poly, samples, loop_start(&poly))?);
    }
    Some(out)
}

/// Index of the loop vertex with the lowest x, then the lowest y: the same start for every slab
/// while the outline keeps its left side, so the sections stay paired in perimeter order.
fn loop_start(poly: &[(f64, f64)]) -> usize {
    let mut start = 0usize;
    for k in 1..poly.len() {
        let (a, b) = (poly[k], poly[start]);
        if a.0 < b.0 - 1e-12 || ((a.0 - b.0).abs() <= 1e-12 && a.1 < b.1 - 1e-12) {
            start = k;
        }
    }
    start
}

/// Samples a closed counter-clockwise loop at `samples` equal arc-length steps from vertex `start`.
fn resample_loop(poly: &[(f64, f64)], samples: usize, start: usize) -> Option<Vec<(f64, f64)>> {
    let n = poly.len();
    if n < 3 || samples < 3 {
        return None;
    }
    let start = start % n;
    let mut seg: Vec<f64> = Vec::with_capacity(n);
    let mut per = 0.0;
    for k in 0..n {
        let a = poly[(start + k) % n];
        let b = poly[(start + k + 1) % n];
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        seg.push(l);
        per += l;
    }
    if per <= 1e-9 {
        return None;
    }
    let mut out = Vec::with_capacity(samples);
    let mut k = 0usize;
    let mut acc = 0.0f64;
    for j in 0..samples {
        let target = per * j as f64 / samples as f64;
        while k + 1 < n && acc + seg[k] < target {
            acc += seg[k];
            k += 1;
        }
        let a = poly[(start + k) % n];
        let b = poly[(start + k + 1) % n];
        let t = if seg[k] > 1e-12 { ((target - acc) / seg[k]).clamp(0.0, 1.0) } else { 0.0 };
        out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
    Some(out)
}

/// The area centroid of a counter-clockwise simple polygon; `None` when its area is zero.
fn area_centroid(poly: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = poly.len();
    let mut a = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for k in 0..n {
        let p = poly[k];
        let q = poly[(k + 1) % n];
        let cross = p.0 * q.1 - q.0 * p.1;
        a += cross;
        cx += (p.0 + q.0) * cross;
        cy += (p.1 + q.1) * cross;
    }
    if a.abs() < 1e-12 {
        return None;
    }
    Some((cx / (3.0 * a), cy / (3.0 * a)))
}

fn signed_area(p: &[(f64, f64)]) -> f64 {
    let n = p.len();
    (0..n).map(|k| p[k].0 * p[(k + 1) % n].1 - p[(k + 1) % n].0 * p[k].1).sum::<f64>() / 2.0
}

fn cross2(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// Samples a simple polygon star-shaped around `centre` at `samples` equal angles, starting from +u.
/// A ray that misses the boundary, or meets it at two different distances, gives `None`.
fn resample_star(poly: &[(f64, f64)], centre: (f64, f64), samples: usize) -> Option<Vec<(f64, f64)>> {
    let n = poly.len();
    if n < 3 {
        return None;
    }
    let mut out = Vec::with_capacity(samples);
    for j in 0..samples {
        let angle = 2.0 * std::f64::consts::PI * j as f64 / samples as f64;
        let dir = (angle.cos(), angle.sin());
        let mut hits: Vec<f64> = Vec::new();
        for k in 0..n {
            let a = (poly[k].0 - centre.0, poly[k].1 - centre.1);
            let b = (poly[(k + 1) % n].0 - centre.0, poly[(k + 1) % n].1 - centre.1);
            let e = (b.0 - a.0, b.1 - a.1);
            let den = cross2(dir, e);
            if den.abs() < 1e-12 {
                continue;
            }
            let t = cross2(a, e) / den;
            let u = cross2(a, dir) / den;
            let edge = -1e-9..=1.0 + 1e-9;
            if t > 1e-9 && edge.contains(&u) {
                hits.push(t);
            }
        }
        hits.sort_by(f64::total_cmp);
        hits.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
        if hits.len() != 1 {
            return None;
        }
        let r = hits[0];
        out.push((centre.0 + r * dir.0, centre.1 + r * dir.1));
    }
    Some(out)
}

type Vertex = (i64, i64);

/// The outer boundaries of the occupied cells, simplified.
fn trace(occupied: &[bool], nx: usize, ny: usize, origin: (f64, f64), c: f64) -> Vec<Vec<(f64, f64)>> {
    let at = |i: i64, j: i64| i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny && occupied[i as usize * ny + j as usize];
    // Each occupied cell's edge against an empty cell, directed so the cell is on its left.
    let mut edges: Vec<(Vertex, Vertex)> = Vec::new();
    for i in 0..nx as i64 {
        for j in 0..ny as i64 {
            if !at(i, j) {
                continue;
            }
            if !at(i, j - 1) {
                edges.push(((i, j), (i + 1, j)));
            }
            if !at(i + 1, j) {
                edges.push(((i + 1, j), (i + 1, j + 1)));
            }
            if !at(i, j + 1) {
                edges.push(((i + 1, j + 1), (i, j + 1)));
            }
            if !at(i - 1, j) {
                edges.push(((i, j + 1), (i, j)));
            }
        }
    }
    let mut leaving: HashMap<Vertex, Vec<usize>> = HashMap::new();
    for (k, e) in edges.iter().enumerate() {
        leaving.entry(e.0).or_default().push(k);
    }
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for s in 0..edges.len() {
        if used[s] {
            continue;
        }
        let mut ring: Vec<Vertex> = Vec::new();
        let mut k = s;
        let closed = loop {
            used[k] = true;
            ring.push(edges[k].0);
            let end = edges[k].1;
            if end == edges[s].0 {
                break true;
            }
            match leaving.get(&end).and_then(|v| v.iter().copied().find(|&n| !used[n])) {
                Some(n) => k = n,
                None => break false,
            }
        };
        // Counter-clockwise rings are outlines; clockwise ones are holes, which are filled.
        if closed && ring.len() >= 4 && area(&ring) > 0.0 {
            let pts = simplify(&ring, 0.3);
            if pts.len() >= 3 {
                out.push(pts.iter().map(|&(x, y)| (origin.0 + x as f64 * c, origin.1 + y as f64 * c)).collect());
            }
        }
    }
    out
}

/// The area, positive counter-clockwise.
fn area(ring: &[Vertex]) -> f64 {
    let n = ring.len();
    (0..n).map(|k| (ring[k].0 * ring[(k + 1) % n].1 - ring[(k + 1) % n].0 * ring[k].1) as f64).sum::<f64>() / 2.0
}

/// A closed ring with the points on straight runs dropped and then the ones within `tol` cells of
/// the line between their neighbours (Douglas-Peucker), kept as they are on the grid.
fn simplify(ring: &[Vertex], tol: f64) -> Vec<Vertex> {
    let n = ring.len();
    let mut corners: Vec<Vertex> = Vec::new();
    for k in 0..n {
        let (a, b, c) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
        if (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0) != 0 {
            corners.push(b);
        }
    }
    let m = corners.len();
    if m <= 4 {
        return corners;
    }
    // Split at the point farthest from the first, so each half is an open chain.
    let far = (1..m).max_by_key(|&k| (corners[k].0 - corners[0].0).pow(2) + (corners[k].1 - corners[0].1).pow(2)).unwrap_or(1);
    let mut keep = vec![false; m];
    keep[0] = true;
    keep[far] = true;
    dp(&corners, 0, far, tol, &mut keep);
    let mut wrapped: Vec<Vertex> = corners[far..].to_vec();
    wrapped.extend_from_slice(&corners[..1]);
    let mut keep2 = vec![false; wrapped.len()];
    keep2[0] = true;
    let last = wrapped.len() - 1;
    keep2[last] = true;
    dp(&wrapped, 0, last, tol, &mut keep2);
    let mut out: Vec<Vertex> = (0..=far).filter(|&k| keep[k]).map(|k| corners[k]).collect();
    out.extend((1..last).filter(|&k| keep2[k]).map(|k| wrapped[k]));
    out
}

fn dp(p: &[Vertex], a: usize, b: usize, tol: f64, keep: &mut [bool]) {
    if b <= a + 1 {
        return;
    }
    let (ax, ay, bx, by) = (p[a].0 as f64, p[a].1 as f64, p[b].0 as f64, p[b].1 as f64);
    let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-9);
    let (mut worst, mut at) = (0.0f64, a);
    for (k, q) in p.iter().enumerate().take(b).skip(a + 1) {
        let d = ((bx - ax) * (ay - q.1 as f64) - (ax - q.0 as f64) * (by - ay)).abs() / len;
        if d > worst {
            (worst, at) = (d, k);
        }
    }
    if worst > tol {
        keep[at] = true;
        dp(p, a, at, tol, keep);
        dp(p, at, b, tol, keep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::cuboid;

    fn polygon_area(l: &[(f64, f64)]) -> f64 {
        let n = l.len();
        (0..n).map(|k| l[k].0 * l[(k + 1) % n].1 - l[(k + 1) % n].0 * l[k].1).sum::<f64>() / 2.0
    }

    #[test]
    fn a_box_grows_to_a_rounded_box_within_a_cell_of_the_layer() {
        let mesh = cuboid([0.0, 0.0, 0.0], [20.0, 10.0, 6.0]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [20.0, 10.0, 6.0] };
        let r = 3.0;
        let s = slabs(&mesh, &bounds, r, 6);
        assert_eq!(s.len(), 6);
        assert!((s[0].w0 + 3.0).abs() < 1e-9 && (s[5].w1 - 9.0).abs() < 1e-9);
        // A slab level with the middle of the box: the box's footprint grown by r, corners rounded
        // (26 x 16 less 4 corners of (1 - pi/4) r^2 = 7.7), and on the safe side by under a cell.
        let mid = &s[2];
        assert_eq!(mid.loops.len(), 1);
        let a = polygon_area(&mid.loops[0]);
        assert!(a > 26.0 * 16.0 - 7.7 - 25.0 && a < 26.0 * 16.0 + 50.0, "area {a}");
        let (lo, hi) = mid.loops[0].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |acc, p| (acc.0.min(p.0), acc.1.max(p.0)));
        // Within about a cell (0.375 mm here) of the layer, on either side.
        assert!((-3.0 - 1.2..=-3.0 + 0.4).contains(&lo) && (23.0 - 0.4..23.0 + 1.2).contains(&hi), "u from {lo} to {hi}");
        // The declared extent contains the traced outline.
        let e = extent(&bounds, r);
        assert!(lo >= -e - 1e-9 && hi <= 20.0 + e + 1e-9, "u from {lo} to {hi} outside extent {e}");
        // The slab below the box (inside the layer's reach) is smaller than the middle ones, and
        // the one at the very bottom still exists.
        let bottom = polygon_area(&s[0].loops[0]);
        assert!(bottom < a && bottom > 0.0);
    }

    #[test]
    fn a_hole_through_the_part_is_filled() {
        // A frame: four boxes round a 4 x 4 hole.
        let m = Mesh::merged(&[
            cuboid([0.0, 0.0, 0.0], [12.0, 4.0, 4.0]),
            cuboid([0.0, 8.0, 0.0], [12.0, 12.0, 4.0]),
            cuboid([0.0, 4.0, 0.0], [4.0, 8.0, 4.0]),
            cuboid([8.0, 4.0, 0.0], [12.0, 8.0, 4.0]),
        ]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [12.0, 12.0, 4.0] };
        let s = slabs(&m, &bounds, 3.0, 3);
        assert_eq!(s[1].loops.len(), 1);
    }

    #[test]
    fn two_parts_apart_make_two_outlines() {
        let m = Mesh::merged(&[cuboid([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]), cuboid([40.0, 0.0, 0.0], [45.0, 5.0, 5.0])]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [45.0, 5.0, 5.0] };
        let s = slabs(&m, &bounds, 3.0, 3);
        assert_eq!(s[1].loops.len(), 2);
        // Two loops in a slab cannot be lofted point for point: no smooth sections.
        assert!(smooth_sections(&s, &bounds, 32).is_none());
    }

    #[test]
    fn a_box_gives_smooth_sections_from_bottom_to_top_at_equal_angles() {
        let mesh = cuboid([0.0, 0.0, 0.0], [20.0, 10.0, 6.0]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [20.0, 10.0, 6.0] };
        let s = slabs(&mesh, &bounds, 3.0, 6);
        let sec = smooth_sections(&s, &bounds, 32).unwrap();
        assert_eq!(sec.len(), s.len() + 2);
        assert!((sec[0].0 - s[0].w0).abs() < 1e-12 && (sec[sec.len() - 1].0 - s[5].w1).abs() < 1e-12);
        for (_, loop_) in &sec {
            assert_eq!(loop_.len(), 32);
            // Counter-clockwise around the middle, every point outside the part's footprint.
            assert!(signed_area(loop_) > 0.0);
            let c = (bounds.mid(0), bounds.mid(1));
            for &(x, y) in loop_ {
                assert!((x - c.0).hypot(y - c.1) > 2.5);
            }
        }
    }

    #[test]
    fn a_c_shaped_loop_gets_sections_by_perimeter() {
        // A C-shaped loop: rays from the middle (and round its centroid) meet it twice, so it is
        // sampled at equal arc length instead.
        let loop_ = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 2.0), (2.0, 2.0), (2.0, 8.0), (10.0, 8.0), (10.0, 10.0), (0.0, 10.0)];
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [10.0, 10.0, 9.0] };
        let s: Vec<Slab> = (0..5).map(|k| Slab { w0: k as f64, w1: k as f64 + 1.0, loops: vec![loop_.clone()] }).collect();
        let sec = smooth_sections(&s, &bounds, 24).expect("perimeter sampling gives sections");
        assert_eq!(sec.len(), s.len() + 2);
        for (_, ring) in &sec {
            assert_eq!(ring.len(), 24);
        }
    }

    #[test]
    fn a_concave_loop_off_the_bounds_middle_samples_round_its_own_centroid() {
        // A sweep-corner-like wedge at the top-right of its bounds, its hypotenuse bowed toward the
        // corner: the bounds' middle lies outside it, but the loop is star-shaped round its centroid.
        let loop_ = vec![(-5.0, 10.0), (10.0, 10.0), (10.0, -5.0), (7.0, 0.0), (4.0, 4.0), (0.0, 7.0)];
        let bounds = Bounds { min: [-5.0, -5.0, 0.0], max: [10.0, 10.0, 4.0] };
        let mid = (bounds.mid(0), bounds.mid(1));
        assert!(resample_star(&oriented(&loop_), mid, 16).is_none());
        let s: Vec<Slab> = (0..4).map(|k| Slab { w0: k as f64, w1: k as f64 + 1.0, loops: vec![loop_.clone()] }).collect();
        let sec = smooth_sections(&s, &bounds, 24).expect("centroid fallback gives sections");
        assert_eq!(sec.len(), s.len() + 2);
        for (_, ring) in &sec {
            assert_eq!(ring.len(), 24);
            assert!(signed_area(ring) > 0.0);
        }
    }

    #[test]
    fn a_concave_loop_star_shaped_round_the_middle_still_samples_round_its_centroid() {
        // An L shape (square minus its top-right 3 x 3 corner): star-shaped round the bounds'
        // middle (5, 5) and 4.7% under its hull, so it counts as concave and is enforced round its
        // area centroid (423.5 / 91 = 4.6538).
        let loop_ = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 7.0), (7.0, 7.0), (7.0, 10.0), (0.0, 10.0)];
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [10.0, 10.0, 4.0] };
        let mid = (bounds.mid(0), bounds.mid(1));
        assert!(resample_star(&oriented(&loop_), mid, 16).is_some());
        assert!(is_concave(&oriented(&loop_)));
        // A square with a small corner clipped (about 2% under its hull, like grid steps) is not.
        assert!(!is_concave(&[(0.0, 0.0), (10.0, 0.0), (10.0, 9.0), (9.0, 10.0), (0.0, 10.0)]));
        let s: Vec<Slab> = (0..4).map(|k| Slab { w0: k as f64, w1: k as f64 + 1.0, loops: vec![loop_.clone()] }).collect();
        let sec = smooth_sections(&s, &bounds, 24).expect("concave sections");
        let ring = &sec[2].1;
        // The +u sample sits on x = 10 at the centroid's y (4.6538), not at the middle's y (5).
        assert!((ring[0].0 - 10.0).abs() < 1e-6, "ring[0] = {:?}", ring[0]);
        assert!((ring[0].1 - 423.5 / 91.0).abs() < 1e-6, "ring[0] = {:?}", ring[0]);
    }

    #[test]
    fn a_tab_on_the_left_starts_at_its_lowest_left_vertex() {
        // The perimeter sampling starts every loop at its lowest-x, then lowest-y vertex: a later
        // tab further left moves the start, which is the known trade-off (see issue #39).
        let tabbed = vec![
            (-5.0, 4.0),
            (0.0, 4.0),
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
            (0.0, 6.0),
            (-5.0, 6.0),
        ];
        let slabs = vec![Slab { w0: 0.0, w1: 1.0, loops: vec![tabbed.clone()] }];
        let rings = resample_perimeters(&slabs, 16).expect("perimeter ring");
        assert!((rings[0][0].0 + 5.0).abs() < 1e-9 && (rings[0][0].1 - 4.0).abs() < 1e-9);
    }

    #[test]
    fn a_box_gives_one_prism_outline_grown_by_the_layer_within_a_cell() {
        let mesh = cuboid([0.0, 0.0, 0.0], [20.0, 10.0, 6.0]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [20.0, 10.0, 6.0] };
        let r = 3.0;
        let p = prism(&mesh, &bounds, r);
        assert_eq!(p.len(), 1);
        let a = polygon_area(&p[0]);
        // The box's footprint grown by r, corners square from the grid: (26 x 16) within a cell.
        assert!(signed_area(&p[0]) > 0.0);
        assert!((a - 26.0 * 16.0).abs() < 26.0 + 16.0 + 4.0, "area {a}");
        let (lo, hi) = p[0].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |acc, q| (acc.0.min(q.0), acc.1.max(q.0)));
        assert!((-r - 1.2..=-r + 0.4).contains(&lo) && (20.0 + r - 0.4..20.0 + r + 1.2).contains(&hi), "u from {lo} to {hi}");
        // The grown outline never comes closer to the part than a cell inside the layer, at its widest.
        let (vlo, vhi) = p[0].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |acc, q| (acc.0.min(q.1), acc.1.max(q.1)));
        assert!(vlo <= -r + 0.4 && vlo >= -r - 1.2 && vhi >= 10.0 + r - 0.4 && vhi <= 10.0 + r + 1.2, "v from {vlo} to {vhi}");
    }

    #[test]
    fn a_prism_fills_a_hole_and_keeps_two_parts_apart_apart() {
        // A frame round a 4 x 4 hole: one outline, the hole filled.
        let frame = Mesh::merged(&[
            cuboid([0.0, 0.0, 0.0], [12.0, 4.0, 4.0]),
            cuboid([0.0, 8.0, 0.0], [12.0, 12.0, 4.0]),
            cuboid([0.0, 4.0, 0.0], [4.0, 8.0, 4.0]),
            cuboid([8.0, 4.0, 0.0], [12.0, 8.0, 4.0]),
        ]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [12.0, 12.0, 4.0] };
        let p = prism(&frame, &bounds, 3.0);
        assert_eq!(p.len(), 1);
        // Two parts further apart than twice the reach keep two prism outlines.
        let apart = Mesh::merged(&[cuboid([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]), cuboid([40.0, 0.0, 0.0], [45.0, 5.0, 5.0])]);
        let bounds = Bounds { min: [0.0, 0.0, 0.0], max: [45.0, 5.0, 5.0] };
        let p = prism(&apart, &bounds, 3.0);
        assert_eq!(p.len(), 2);
    }
}
