//! The walking grid: small cells, each walkable or blocked. Tapping somewhere walks you there along
//! the shortest path.

use bevy::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Walking grid cells are this small, so a bed blocks about what it looks like.
pub const CELL: f32 = 4.0;
/// How far the middle of your feet keeps from anything solid: the feet's radius, no more, so a gap one
/// 16 px tile wide stays open. Cells are blocked where the feet would overlap something, so a route only has
/// to keep its centre line on open cells.
pub const CLEAR: f32 = 6.0;
/// How close a route can come to something it keeps `CLEAR` of: a point on a leg is in an open cell, whose
/// middle is `CLEAR` away, but the point can sit up to half a cell's diagonal nearer. Your walking
/// collider is this size, so a planned walk never snags on a corner.
pub const ROUTE_ROOM: f32 = CLEAR - CELL * 0.75;

#[derive(Resource, Clone)]
pub struct NavGrid {
    pub width: i32,
    pub height: i32,
    blocked: Vec<bool>,
}

pub type Cell = IVec2;

const STEPS8: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

impl NavGrid {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            blocked: vec![false; (width * height) as usize],
        }
    }

    /// A grid covering a map of `size` world units.
    pub fn for_size(size: Vec2) -> Self {
        Self::new((size.x / CELL).ceil() as i32, (size.y / CELL).ceil() as i32)
    }

    pub fn cell_at(&self, pos: Vec2) -> Cell {
        (pos / CELL).floor().as_ivec2()
    }

    pub fn centre(&self, cell: Cell) -> Vec2 {
        (cell.as_vec2() + 0.5) * CELL
    }

    fn index(&self, cell: Cell) -> Option<usize> {
        (cell.x >= 0 && cell.y >= 0 && cell.x < self.width && cell.y < self.height)
            .then(|| (cell.y * self.width + cell.x) as usize)
    }

    fn cell_of(&self, i: usize) -> Cell {
        IVec2::new(i as i32 % self.width, i as i32 / self.width)
    }

    pub fn walkable(&self, cell: Cell) -> bool {
        self.index(cell).is_some_and(|i| !self.blocked[i])
    }

    /// Block every cell where your feet would touch a solid rectangle (world units, centre and half
    /// size): the rectangle grown by `CLEAR`, with rounded corners so you can step round them.
    pub fn block_rect(&mut self, centre: Vec2, half: Vec2) {
        let min = self.cell_at(centre - half - CLEAR);
        let max = self.cell_at(centre + half + CLEAR);
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let c = IVec2::new(x, y);
                let d = ((self.centre(c) - centre).abs() - half).max(Vec2::ZERO);
                if d.length() < CLEAR
                    && let Some(i) = self.index(c)
                {
                    self.blocked[i] = true;
                }
            }
        }
    }

    /// A copy with every cell within `keep` of a way out blocked, so a route passes doors instead of stepping
    /// through them (stepping on a door goes in). Ways out the walk starts next to stay open, to walk away from.
    pub fn avoiding(&self, zones: &[Rect], keep: f32, from: Vec2) -> NavGrid {
        let mut g = self.clone();
        for zone in zones.iter().map(|z| z.inflate(keep)).filter(|z| !z.contains(from)) {
            let (min, max) = (self.cell_at(zone.min), self.cell_at(zone.max));
            for y in min.y..=max.y {
                for x in min.x..=max.x {
                    let c = IVec2::new(x, y);
                    if zone.contains(self.centre(c))
                        && let Some(i) = self.index(c)
                    {
                        g.blocked[i] = true;
                    }
                }
            }
        }
        g
    }

    /// The walkable cell closest to `cell`, searching outwards ring by ring.
    pub fn nearest_walkable(&self, cell: Cell) -> Option<Cell> {
        if self.walkable(cell) {
            return Some(cell);
        }
        for r in 1..self.width.max(self.height) {
            let mut best: Option<(i32, Cell)> = None;
            for y in -r..=r {
                for x in -r..=r {
                    if x.abs() != r && y.abs() != r {
                        continue;
                    }
                    let c = cell + IVec2::new(x, y);
                    let d = x * x + y * y;
                    if self.walkable(c) && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, c));
                    }
                }
            }
            if let Some((_, c)) = best {
                return Some(c);
            }
        }
        None
    }

    /// Shortest path of cells from `start` to `goal` (both included), moving in 8 directions without
    /// cutting the corners of blocked cells.
    pub fn path(&self, start: Cell, goal: Cell) -> Option<Vec<Cell>> {
        let (si, gi) = (self.index(start)?, self.index(goal)?);
        if !self.walkable(goal) {
            return None;
        }
        // costs in tenths of a cell: 10 straight, 14 diagonal
        let heuristic = |c: Cell| {
            let d = (c - goal).abs();
            10 * d.x.max(d.y) + 4 * d.x.min(d.y)
        };
        let mut cost = vec![i32::MAX; self.blocked.len()];
        let mut from = vec![usize::MAX; self.blocked.len()];
        let mut open = BinaryHeap::new();
        cost[si] = 0;
        open.push(Reverse((heuristic(start), si)));
        while let Some(Reverse((_, i))) = open.pop() {
            if i == gi {
                let mut path = vec![goal];
                let mut at = gi;
                while at != si {
                    at = from[at];
                    path.push(self.cell_of(at));
                }
                path.reverse();
                return Some(path);
            }
            let here = self.cell_of(i);
            for (dx, dy) in STEPS8 {
                let next = here + IVec2::new(dx, dy);
                if !self.walkable(next) {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                if diagonal
                    && !(self.walkable(here + IVec2::new(dx, 0))
                        && self.walkable(here + IVec2::new(0, dy)))
                {
                    continue;
                }
                let n = self.index(next).unwrap();
                let c = cost[i] + if diagonal { 14 } else { 10 };
                if c < cost[n] {
                    cost[n] = c;
                    from[n] = i;
                    open.push(Reverse((c + heuristic(next), n)));
                }
            }
        }
        None
    }

    /// Whether the feet can walk in a straight line from `a` to `b` (the grid already keeps them clear).
    pub fn clear_line(&self, a: Vec2, b: Vec2) -> bool {
        let steps = (a.distance(b) / (CELL / 2.0)).ceil().max(1.0) as i32;
        (0..=steps).all(|s| self.walkable(self.cell_at(a.lerp(b, s as f32 / steps as f32))))
    }

    /// The cell to start a route from: your own, or the nearest open one if you're brushing something.
    fn start(&self, from: Vec2) -> Option<Cell> {
        self.nearest_walkable(self.cell_at(from))
    }

    /// World-space waypoints from `from` to the walkable spot nearest `to`, with corners cut where the
    /// straight line is clear. Empty if there is no way there.
    pub fn route(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let (Some(start), Some(goal)) = (self.start(from), self.nearest_walkable(self.cell_at(to))) else {
            return vec![];
        };
        let Some(cells) = self.path(start, goal) else {
            return vec![];
        };
        let end = if self.cell_at(to) == goal { to } else { self.centre(goal) };
        self.pull(from, cells, end)
    }

    /// The open cell nearest `from` (by walking) that is within `reach` of `to`: where to stand to talk to
    /// someone or look at something. If nowhere in reach can be walked to, the reachable cell closest to `to`.
    pub fn reach(&self, from: Vec2, to: Vec2, reach: f32) -> Option<(Cell, Vec<Cell>)> {
        let start = self.start(from)?;
        let si = self.index(start)?;
        let mut cost = vec![i32::MAX; self.blocked.len()];
        let mut prev = vec![usize::MAX; self.blocked.len()];
        let mut open = BinaryHeap::new();
        cost[si] = 0;
        open.push(Reverse((0, si)));
        let mut closest = (f32::MAX, si);
        let mut found = None;
        while let Some(Reverse((c, i))) = open.pop() {
            if c > cost[i] {
                continue;
            }
            let here = self.cell_of(i);
            let d = self.centre(here).distance(to);
            if d <= reach {
                found = Some(i);
                break;
            }
            if d < closest.0 {
                closest = (d, i);
            }
            for (dx, dy) in STEPS8 {
                let next = here + IVec2::new(dx, dy);
                if !self.walkable(next) {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                if diagonal && !(self.walkable(here + IVec2::new(dx, 0)) && self.walkable(here + IVec2::new(0, dy))) {
                    continue;
                }
                let n = self.index(next).unwrap();
                let nc = c + if diagonal { 14 } else { 10 };
                if nc < cost[n] {
                    cost[n] = nc;
                    prev[n] = i;
                    open.push(Reverse((nc, n)));
                }
            }
        }
        let gi = found.unwrap_or(closest.1);
        let mut cells = vec![self.cell_of(gi)];
        let mut at = gi;
        while at != si {
            at = prev[at];
            cells.push(self.cell_of(at));
        }
        cells.reverse();
        Some((self.cell_of(gi), cells))
    }

    /// Waypoints to the spot nearest `from` (by walking) within `reach` of `to`.
    pub fn route_near(&self, from: Vec2, to: Vec2, reach: f32) -> Vec<Vec2> {
        let Some((goal, cells)) = self.reach(from, to, reach) else {
            return vec![];
        };
        // already there: no need to shuffle onto the cell's middle
        if cells.len() == 1 && from.distance(to) <= reach {
            return vec![from];
        }
        self.pull(from, cells, self.centre(goal))
    }

    /// String-pull a path of cells into a few straight legs: from each point, go as far along the path as a
    /// straight line stays clear.
    fn pull(&self, from: Vec2, cells: Vec<Cell>, end: Vec2) -> Vec<Vec2> {
        let mut points: Vec<Vec2> = cells.iter().map(|c| self.centre(*c)).collect();
        *points.last_mut().unwrap() = end;
        let mut route = vec![];
        let mut at = from;
        let mut i = 0;
        while i < points.len() {
            // furthest point in a clear line, searching forward (a later point can be clear again after a
            // blocked one, but the walk only needs to be short, not the shortest)
            let mut j = i;
            while j + 1 < points.len() && self.clear_line(at, points[j + 1]) {
                j += 1;
            }
            at = points[j];
            route.push(at);
            i = j + 1;
        }
        route
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILE: f32 = 16.0;

    /// A grid from rows of 16 px tiles, written top-down ('#' solid); y grows upwards in the world.
    fn grid(rows: &[&str]) -> NavGrid {
        let h = rows.len() as f32;
        let mut g = NavGrid::for_size(Vec2::new(rows[0].len() as f32 * TILE, h * TILE));
        for (r, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '#' {
                    let centre = Vec2::new(x as f32 + 0.5, h - 1.0 - r as f32 + 0.5) * TILE;
                    g.block_rect(centre, Vec2::splat(TILE / 2.0));
                }
            }
        }
        g
    }

    fn tile(x: i32, y: i32) -> Vec2 {
        Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE
    }

    fn legs_clear(g: &NavGrid, from: Vec2, route: &[Vec2]) {
        let mut at = from;
        for &p in route {
            assert!(g.clear_line(at, p), "{at} -> {p}");
            at = p;
        }
    }

    #[test]
    fn blocking_keeps_to_the_object() {
        // a 32 x 24 bed blocks only your clearance around it, not whole 16 px tiles
        let mut g = NavGrid::for_size(Vec2::splat(160.0));
        g.block_rect(Vec2::new(80.0, 80.0), Vec2::new(16.0, 12.0));
        let open = |p: Vec2| g.walkable(g.cell_at(p));
        assert!(!open(Vec2::new(80.0, 80.0)));
        assert!(!open(Vec2::new(80.0, 80.0 - 12.0 - 2.0)));
        assert!(open(Vec2::new(80.0, 80.0 - 12.0 - CLEAR - CELL)));
        assert!(open(Vec2::new(80.0 + 16.0 + CLEAR + CELL, 80.0)));
        // corners are rounded
        assert!(open(Vec2::new(80.0 + 16.0 + 5.0, 80.0 + 12.0 + 5.0)));
    }

    #[test]
    fn path_goes_around_a_wall() {
        let g = grid(&["......", ".####.", ".#....", "......"]);
        let from = tile(0, 0);
        let to = tile(3, 1);
        let route = g.route(from, to);
        assert_eq!(route.last(), Some(&to));
        legs_clear(&g, from, &route);
    }

    #[test]
    fn no_squeezing_through_a_diagonal_gap() {
        let g = grid(&[".#", "#."]);
        assert!(g.route(tile(0, 1), tile(1, 0)).is_empty());
    }

    #[test]
    fn open_ground_is_one_straight_line() {
        let g = NavGrid::for_size(Vec2::splat(160.0));
        let route = g.route(Vec2::new(8.0, 8.0), Vec2::new(150.0, 100.0));
        assert_eq!(route, vec![Vec2::new(150.0, 100.0)]);
    }

    #[test]
    fn every_route_leg_is_clear() {
        let g = grid(&[
            "..........",
            "..#####...",
            "......#...",
            "..###.#...",
            "....#.....",
            "..........",
        ]);
        let from = tile(0, 0);
        let route = g.route(from, tile(5, 2));
        assert!(!route.is_empty());
        legs_clear(&g, from, &route);
    }

    #[test]
    fn routes_keep_the_feet_off_whatever_they_pass() {
        // crates scattered in a yard; walks between many spots never come within ROUTE_ROOM of one
        let mut g = NavGrid::for_size(Vec2::new(160.0, 120.0));
        let crates = [Vec2::new(50.0, 40.0), Vec2::new(70.0, 70.0), Vec2::new(110.0, 50.0), Vec2::new(95.0, 90.0)];
        for c in crates {
            g.block_rect(c, Vec2::splat(5.0));
        }
        let room = |p: Vec2| {
            crates.iter().map(|c| ((p - *c).abs() - Vec2::splat(5.0)).max(Vec2::ZERO).length()).fold(f32::MAX, f32::min)
        };
        let spots = [Vec2::new(10.0, 10.0), Vec2::new(150.0, 110.0), Vec2::new(60.0, 55.0), Vec2::new(150.0, 10.0),
            Vec2::new(10.0, 110.0), Vec2::new(85.0, 30.0), Vec2::new(120.0, 75.0)];
        for from in spots {
            for to in spots {
                let mut at = from;
                for p in g.route(from, to) {
                    for s in 0..=40 {
                        let q = at.lerp(p, s as f32 / 40.0);
                        assert!(room(q) >= ROUTE_ROOM - 0.01, "{from} -> {to} passes {q} {} from a crate", room(q));
                    }
                    at = p;
                }
            }
        }
    }

    #[test]
    fn walking_up_to_someone_stops_on_the_near_side() {
        // someone in the middle of a room: you come from the left and stop left of them
        let mut g = NavGrid::for_size(Vec2::new(200.0, 100.0));
        let them = Vec2::new(100.0, 50.0);
        g.block_rect(them, Vec2::splat(5.0));
        let from = Vec2::new(10.0, 50.0);
        let route = g.route_near(from, them, 22.0);
        let end = *route.last().unwrap();
        assert!(end.distance(them) <= 22.0);
        assert!(end.x < them.x);
        legs_clear(&g, from, &route);
    }

    #[test]
    fn someone_behind_a_counter_is_talked_to_across_it() {
        // the counter (a wall with no way round) is between: you walk up to it, not around the world
        let g = grid(&[
            "........",
            "........",
            "########",
            "........",
        ]);
        let them = tile(4, 2) + Vec2::new(0.0, -4.0);
        let from = tile(0, 0);
        let (cell, _) = g.reach(from, them, 30.0).unwrap();
        assert!(g.centre(cell).distance(them) <= 30.0);
        assert!(g.centre(cell).y < TILE);
    }

    #[test]
    fn walking_past_a_door_does_not_step_on_it() {
        // a door in the middle of a wall's face: walking along the wall goes round the door's spot
        let g = grid(&["..........", "##########", ".........."]);
        let door = Rect::from_center_size(Vec2::new(80.0, 15.0), Vec2::splat(18.0));
        let from = Vec2::new(8.0, 8.0);
        let to = Vec2::new(152.0, 8.0);
        let route = g.avoiding(&[door], 2.0, from).route(from, to);
        assert_eq!(route.last(), Some(&to));
        let mut at = from;
        for &p in &route {
            for s in 0..=20 {
                assert!(!door.contains(at.lerp(p, s as f32 / 20.0)), "{at} -> {p}");
            }
            at = p;
        }
    }

    #[test]
    fn out_of_reach_walks_as_close_as_it_can() {
        let g = grid(&["........", "########", "........", "........"]);
        let them = tile(4, 3);
        let route = g.route_near(tile(0, 0), them, 20.0);
        let end = *route.last().unwrap();
        assert!(end.y < 2.0 * TILE);
        assert!((end.x - them.x).abs() <= CELL);
    }
}
