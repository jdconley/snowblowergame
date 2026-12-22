//! The places you clear. A map is plain data: shapes on a 128 m square, x east and y south. The server
//! sends it when a round starts and clients build what they draw from it, so a new map needs no app
//! release.

use crate::config::*;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::f64::consts::{FRAC_PI_2, PI};

/// Something you can't drive through: a box (min corner, `w` x `h`) or, with `w` 0, a round of radius `r`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solid {
    pub k: Cow<'static, str>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub r: f64,
    /// Colour, 0xRRGGBB.
    pub c: u32,
    /// Height, metres.
    pub z: f64,
    /// Which side the front faces: 0 north, 1 east, 2 south, 3 west.
    pub f: u8,
}

impl Solid {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        if self.w > 0.0 {
            x > self.x && x < self.x + self.w && y > self.y && y < self.y + self.h
        } else {
            (x - self.x).powi(2) + (y - self.y).powi(2) < self.r * self.r
        }
    }
    /// Buildings stop thrown snow; it sails over everything else.
    pub fn stops_snow(&self) -> bool {
        matches!(&*self.k, "house" | "shop" | "church")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Paint {
    Rect {
        c: u32,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
    /// `dash` 0 is a solid line.
    Line {
        c: u32,
        a: (f64, f64),
        b: (f64, f64),
        w: f64,
        dash: f64,
    },
    Ring {
        c: u32,
        x: f64,
        y: f64,
        r: f64,
        w: f64,
    },
    Disc {
        c: u32,
        x: f64,
        y: f64,
        r: f64,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zone {
    pub name: Cow<'static, str>,
    pub rects: Vec<Rect>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapDef {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub solids: Vec<Solid>,
    pub zones: Vec<Zone>,
    pub fires: Vec<Point>,
    pub paint: Vec<Paint>,
    /// x, y, heading.
    #[serde(skip)]
    pub spawns: Vec<(f64, f64, f64)>,
}

pub mod paint {
    pub const GRASS: u32 = 0x8fbf6a;
    pub const LAWN: u32 = 0xa3cc78;
    pub const ASPHALT: u32 = 0x5d6470;
    pub const LOT: u32 = 0x6f7683;
    pub const WALK: u32 = 0xc9c4b8;
    pub const DRIVE: u32 = 0xaaa59c;
    pub const WHITE: u32 = 0xf2f2ee;
    pub const YELLOW: u32 = 0xf4b92e;
    pub const COURT: u32 = 0xc9673f;
    pub const COURT_IN: u32 = 0x3f7fb5;
    pub const ICE: u32 = 0xbfe6f5;
    pub const RED: u32 = 0xc8443c;
    pub const PLAZA: u32 = 0xd8bd97;
    pub const BRICK: u32 = 0xb9795f;
    pub const SAND: u32 = 0xe3cd96;
    pub const POOL: u32 = 0x58b8dc;
    pub const TENNIS: u32 = 0x4d9a6a;
}
use paint::*;

const BARN: u32 = 0xb5493f;
const BLUE: u32 = 0x5b87b8;
const MUSTARD: u32 = 0xd9a441;
const SAGE: u32 = 0x87a67c;
const CREAM: u32 = 0xe6d8bd;
const BRICK_WALL: u32 = 0xa85a46;
const TEAL: u32 = 0x3f8f8c;
const PLUM: u32 = 0x80587e;
const SLATE: u32 = 0x6a7685;
const CARS: [u32; 7] = [0xd94f3d, 0x3f78c9, 0xe9b93a, 0x4ba36b, 0xe8e6df, 0x444c58, 0x8d5bb0];

const N: f64 = -FRAC_PI_2;
const S: f64 = FRAC_PI_2;
const E: f64 = 0.0;
const W: f64 = PI;

#[derive(Default)]
struct Draw {
    paint: Vec<Paint>,
    solids: Vec<Solid>,
    zones: Vec<Zone>,
}

impl Draw {
    fn rect(&mut self, c: u32, x: f64, y: f64, w: f64, h: f64) {
        self.paint.push(Paint::Rect { c, x, y, w, h });
    }
    fn line(&mut self, c: u32, a: (f64, f64), b: (f64, f64), w: f64, dash: f64) {
        self.paint.push(Paint::Line { c, a, b, w, dash });
    }
    /// The outline of a box.
    fn frame(&mut self, c: u32, x: f64, y: f64, w: f64, h: f64) {
        let p = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        for i in 0..4 {
            self.line(c, p[i], p[(i + 1) % 4], 0.2, 0.0);
        }
    }
    fn ring(&mut self, c: u32, x: f64, y: f64, r: f64, w: f64) {
        self.paint.push(Paint::Ring { c, x, y, r, w });
    }
    #[allow(clippy::too_many_arguments)]
    fn solid(&mut self, k: &'static str, x: f64, y: f64, w: f64, h: f64, c: u32, z: f64, f: u8) {
        self.solids.push(Solid { k: k.into(), x, y, w, h, r: 0.0, c, z, f });
    }
    fn round(&mut self, k: &'static str, r: f64, at: &[(f64, f64)]) {
        for &(x, y) in at {
            self.solids.push(Solid { k: k.into(), x, y, w: 0.0, h: 0.0, r, c: 0, z: 2.0, f: 2 });
        }
    }
    fn zone(&mut self, name: &'static str, rects: &[(f64, f64, f64, f64)]) {
        self.zones
            .push(Zone { name: name.into(), rects: rects.iter().map(|&(x, y, w, h)| Rect { x, y, w, h }).collect() });
    }
    /// A row of parking bays running east, with cars in the ones listed.
    fn bays(&mut self, x: f64, y: f64, n: usize, cars: &[usize], f: u8) {
        for i in 0..=n {
            let bx = x + i as f64 * 3.0;
            self.line(WHITE, (bx, y), (bx, y + 5.0), 0.15, 0.0);
        }
        for &i in cars {
            let c = CARS[(i * 5 + (x + y) as usize) % CARS.len()];
            self.solid("car", x + i as f64 * 3.0 + 0.6, y + 0.6, 1.8, 3.8, c, 1.3, f);
        }
    }
    fn done(
        mut self,
        id: &'static str,
        name: &'static str,
        fires: &[(f64, f64)],
        spawns: &[(f64, f64, f64)],
    ) -> MapDef {
        self.round("firepit", FIRE_PIT, fires);
        MapDef {
            id: id.into(),
            name: name.into(),
            solids: self.solids,
            zones: self.zones,
            fires: fires.iter().map(|&(x, y)| Point { x, y }).collect(),
            paint: self.paint,
            spawns: spawns.to_vec(),
        }
    }
}

fn maple_street() -> MapDef {
    let mut d = Draw::default();
    d.rect(GRASS, 0.0, 0.0, WORLD, WORLD);
    // The crossroads: an avenue and a street, with sidewalks.
    d.rect(WALK, 55.0, 0.0, 18.0, WORLD);
    d.rect(WALK, 0.0, 55.0, WORLD, 18.0);
    d.rect(ASPHALT, 58.0, 0.0, 12.0, WORLD);
    d.rect(ASPHALT, 0.0, 58.0, WORLD, 12.0);
    for (a, b) in [(0.0, 54.0), (74.0, 128.0)] {
        d.line(YELLOW, (64.0, a), (64.0, b), 0.25, 2.0);
        d.line(YELLOW, (a, 64.0), (b, 64.0), 0.25, 2.0);
    }
    for i in 0..6 {
        let o = 58.9 + i as f64 * 2.0;
        d.rect(WHITE, o, 55.4, 0.9, 2.2);
        d.rect(WHITE, o, 70.4, 0.9, 2.2);
        d.rect(WHITE, 55.4, o, 2.2, 0.9);
        d.rect(WHITE, 70.4, o, 2.2, 0.9);
    }
    // North-west: houses and their driveways.
    d.rect(LAWN, 2.0, 2.0, 51.0, 51.0);
    d.rect(DRIVE, 16.0, 24.0, 8.0, 31.0);
    d.rect(DRIVE, 38.0, 18.0, 8.0, 37.0);
    d.rect(WALK, 2.0, 20.0, 14.0, 3.0);
    d.solid("house", 4.0, 24.0, 11.0, 12.0, BARN, 3.2, 2);
    d.solid("house", 26.0, 24.0, 11.0, 13.0, BLUE, 3.4, 2);
    d.solid("house", 18.0, 4.0, 13.0, 10.0, MUSTARD, 3.2, 2);
    d.solid("house", 47.0, 20.0, 5.0, 6.0, SAGE, 2.2, 2);
    d.solid("car", 18.8, 26.0, 1.8, 3.8, CARS[0], 1.3, 2);
    d.solid("hedge", 2.0, 44.0, 12.0, 1.5, 0, 1.1, 2);
    d.solid("hedge", 26.0, 44.0, 10.0, 1.5, 0, 1.1, 2);
    d.round("pine", 0.8, &[(8.0, 10.0), (36.0, 8.0), (44.0, 10.0), (50.0, 34.0), (6.0, 49.0), (31.0, 49.0)]);
    // North-east: the diner's lot and a basketball court.
    d.rect(LOT, 76.0, 26.0, 34.0, 27.0);
    d.rect(COURT, 80.0, 4.0, 26.0, 15.0);
    d.rect(COURT_IN, 82.0, 6.0, 22.0, 11.0);
    d.ring(WHITE, 93.0, 11.5, 2.2, 0.2);
    d.line(WHITE, (93.0, 6.0), (93.0, 17.0), 0.2, 0.0);
    d.frame(WHITE, 82.0, 6.0, 22.0, 11.0);
    d.solid("shop", 112.0, 28.0, 13.0, 22.0, TEAL, 3.4, 3);
    d.round("hoop", 0.3, &[(80.8, 11.5), (105.2, 11.5)]);
    d.bays(78.0, 27.0, 10, &[1, 4, 8], 2);
    d.bays(78.0, 47.0, 10, &[2, 6, 7], 0);
    d.round("tree", 0.6, &[(112.0, 8.0), (118.0, 16.0), (122.0, 6.0), (78.0, 22.5), (108.0, 22.5)]);
    // South-west: the park, its rink and playground.
    d.rect(LAWN, 2.0, 75.0, 51.0, 51.0);
    d.rect(WALK, 2.0, 98.0, 51.0, 3.0);
    d.rect(WALK, 26.0, 75.0, 3.0, 51.0);
    d.rect(ICE, 5.0, 78.0, 18.0, 17.0);
    d.ring(RED, 14.0, 86.5, 3.0, 0.2);
    d.line(RED, (14.0, 78.0), (14.0, 95.0), 0.25, 0.0);
    d.rect(SAND, 33.0, 79.0, 17.0, 15.0);
    d.solid("bench", 24.0, 80.0, 1.0, 3.0, 0, 0.8, 1);
    d.solid("bench", 24.0, 89.0, 1.0, 3.0, 0, 0.8, 1);
    d.solid("block", 39.0, 84.0, 3.0, 4.0, 0xe0533d, 2.4, 2);
    d.solid("block", 45.0, 82.0, 2.0, 2.0, 0x3f78c9, 1.5, 2);
    d.round("snowman", 0.9, &[(12.0, 112.0), (40.0, 108.0)]);
    d.round(
        "pine",
        0.8,
        &[
            (6.0, 106.0),
            (20.0, 120.0),
            (8.0, 122.0),
            (36.0, 118.0),
            (48.0, 104.0),
            (50.0, 122.0),
            (34.0, 102.5),
            (49.0, 76.5),
        ],
    );
    // South-east: the fire station's apron, the church plaza and the school yard.
    d.rect(LOT, 78.0, 75.0, 22.0, 14.0);
    d.rect(PLAZA, 106.0, 88.0, 18.0, 14.0);
    d.rect(LOT, 76.0, 106.0, 26.0, 18.0);
    d.ring(BRICK, 115.0, 95.0, 4.0, 0.5);
    d.frame(YELLOW, 82.0, 110.0, 16.0, 10.0);
    d.line(YELLOW, (90.0, 110.0), (90.0, 120.0), 0.2, 0.0);
    d.solid("shop", 78.0, 90.0, 22.0, 9.0, BRICK_WALL, 3.8, 0);
    d.solid("church", 108.0, 104.0, 14.0, 16.0, CREAM, 4.0, 0);
    d.solid("truck", 81.0, 78.0, 2.6, 7.0, 0xd23b2e, 2.2, 0);
    d.solid("hedge", 104.0, 106.0, 1.5, 14.0, 0, 1.1, 2);
    d.round("tree", 0.6, &[(104.0, 78.0), (112.0, 80.0), (122.0, 78.0), (125.0, 122.0), (74.5, 101.0), (104.0, 84.0)]);
    d.round(
        "lamp",
        0.3,
        &[
            (56.2, 30.0),
            (71.8, 44.0),
            (56.2, 84.0),
            (71.8, 98.0),
            (30.0, 56.2),
            (96.0, 56.2),
            (34.0, 71.8),
            (100.0, 71.8),
        ],
    );
    d.zone("Number 12", &[(16.0, 24.0, 8.0, 31.0)]);
    d.zone("Number 14", &[(38.0, 18.0, 8.0, 37.0)]);
    d.zone("The Crossroads", &[(58.0, 58.0, 12.0, 12.0)]);
    d.zone("Diner Lot", &[(76.0, 26.0, 34.0, 27.0)]);
    d.zone("The Court", &[(80.0, 4.0, 26.0, 15.0)]);
    d.zone("Ice Rink", &[(5.0, 78.0, 18.0, 17.0)]);
    d.zone("Playground", &[(33.0, 79.0, 17.0, 15.0)]);
    d.zone("Station Apron", &[(78.0, 75.0, 22.0, 14.0)]);
    d.zone("Church Plaza", &[(106.0, 88.0, 18.0, 14.0)]);
    d.zone("School Yard", &[(76.0, 106.0, 26.0, 18.0)]);
    // Short, open approaches let newcomers discover a zone on their first pass.
    d.zone("West Gate", &[(10.0, 59.0, 7.0, 10.0)]);
    d.zone("East Gate", &[(111.0, 59.0, 7.0, 10.0)]);
    d.done(
        "maple-v2",
        "Maple Street",
        &[(64.0, 34.0), (64.0, 96.0), (28.0, 64.0)],
        &[
            (4.0, 61.0, E),
            (4.0, 67.0, E),
            (124.0, 61.0, W),
            (124.0, 67.0, W),
            (40.0, 4.0, S),
            (70.0, 10.0, E),
            (58.0, 115.0, E),
            (88.0, 125.0, N),
            (27.5, 108.0, N - 0.5),
            (5.0, 17.0, E + 0.45),
            (120.0, 22.0, W + 0.45),
            (120.0, 84.0, S),
        ],
    )
}

fn mega_mart() -> MapDef {
    let mut d = Draw::default();
    d.rect(GRASS, 0.0, 0.0, WORLD, WORLD);
    d.rect(ASPHALT, 2.0, 24.0, 124.0, 102.0);
    d.rect(ASPHALT, 2.0, 2.0, 20.0, 24.0);
    d.rect(WALK, 22.0, 22.0, 84.0, 5.0);
    d.rect(LOT, 106.0, 2.0, 20.0, 22.0);
    d.solid("shop", 24.0, 3.0, 80.0, 19.0, 0x3e78b8, 4.4, 2);
    // Four big lots either side of a planted centre lane.
    let lots: [(f64, f64, &[usize], &[usize]); 4] = [
        (8.0, 34.0, &[1, 5, 9], &[0, 3, 12]),
        (72.0, 34.0, &[2, 6, 13], &[4, 8, 10]),
        (8.0, 70.0, &[3, 8], &[1, 6, 11]),
        (72.0, 70.0, &[0, 7, 11], &[2, 5, 14]),
    ];
    for (x, y, a, b) in lots {
        d.rect(LOT, x, y, 48.0, 26.0);
        d.bays(x + 1.5, y + 1.0, 15, a, 2);
        d.bays(x + 1.5, y + 20.0, 15, b, 0);
        d.line(YELLOW, (x + 2.0, y + 13.0), (x + 46.0, y + 13.0), 0.2, 1.5);
    }
    d.round("tree", 0.6, &[(64.0, 44.0), (64.0, 52.0), (64.0, 76.0), (64.0, 84.0)]);
    d.solid("hedge", 63.25, 37.5, 1.5, 3.5, 0, 1.0, 2);
    d.solid("hedge", 63.25, 89.0, 1.5, 3.5, 0, 1.0, 2);
    // The entrance, a loading dock, the garden centre, the gas station and a drive-through.
    d.rect(PLAZA, 48.0, 22.0, 32.0, 8.0);
    d.rect(YELLOW, 48.0, 29.6, 32.0, 0.4);
    d.rect(LOT, 3.0, 4.0, 18.0, 18.0);
    d.line(YELLOW, (8.0, 4.0), (8.0, 14.0), 0.3, 0.0);
    d.line(YELLOW, (14.0, 4.0), (14.0, 14.0), 0.3, 0.0);
    d.solid("truck", 9.6, 4.5, 2.8, 8.0, 0xe8e6df, 2.6, 2);
    d.rect(TENNIS, 108.0, 4.0, 16.0, 17.0);
    for (x, y) in [(110.0, 8.0), (110.0, 14.0), (116.0, 8.0), (116.0, 14.0)] {
        d.solid("planter", x, y, 4.0, 1.2, 0, 0.8, 2);
    }
    d.rect(LOT, 8.0, 102.0, 30.0, 22.0);
    d.rect(DRIVE, 13.0, 106.0, 20.0, 10.0);
    d.solid("pump", 16.0, 109.5, 3.0, 1.5, 0xd94f3d, 1.7, 2);
    d.solid("pump", 26.0, 109.5, 3.0, 1.5, 0xd94f3d, 1.7, 2);
    d.solid("shop", 40.0, 110.0, 10.0, 12.0, BARN, 3.2, 3);
    d.rect(LOT, 78.0, 102.0, 42.0, 6.0);
    d.rect(LOT, 78.0, 108.0, 6.0, 10.0);
    d.rect(LOT, 78.0, 118.0, 42.0, 6.0);
    d.line(WHITE, (81.0, 105.0), (118.0, 105.0), 0.2, 1.5);
    d.line(WHITE, (81.0, 121.0), (118.0, 121.0), 0.2, 1.5);
    d.solid("shop", 88.0, 109.0, 26.0, 8.0, MUSTARD, 3.2, 0);
    d.round("lamp", 0.3, &[(64.0, 33.0), (5.0, 60.0), (123.0, 60.0), (54.0, 112.0), (72.0, 112.0)]);
    d.round("pine", 0.8, &[(4.0, 99.0), (124.0, 99.0), (54.0, 124.0), (74.0, 124.0), (123.5, 31.0)]);
    d.round("snowman", 0.9, &[(63.0, 119.0)]);
    // The parked cars mark the edge of each lot. Plow the central lanes,
    // without having to reach the snow trapped between parked cars.
    d.zone("Lot A", &[(8.0, 40.0, 48.0, 14.0)]);
    d.zone("Lot B", &[(72.0, 40.0, 48.0, 14.0)]);
    d.zone("Lot C", &[(8.0, 76.0, 48.0, 14.0)]);
    d.zone("Lot D", &[(72.0, 76.0, 48.0, 14.0)]);
    d.zone("Front Doors", &[(48.0, 22.0, 32.0, 8.0)]);
    d.zone("Loading Dock", &[(3.0, 4.0, 18.0, 18.0)]);
    d.zone("Garden Centre", &[(108.0, 4.0, 16.0, 17.0)]);
    d.zone("Gas Station", &[(8.0, 102.0, 30.0, 22.0)]);
    d.zone("Drive-Thru", &[(78.0, 102.0, 42.0, 6.0), (78.0, 108.0, 6.0, 10.0), (78.0, 118.0, 42.0, 6.0)]);
    d.zone("Pickup", &[(8.0, 26.0, 16.0, 6.0)]);
    d.zone("Returns", &[(104.0, 26.0, 16.0, 6.0)]);
    d.zone("South Gate", &[(56.0, 113.0, 16.0, 7.0)]);
    d.done(
        "megamart-v2",
        "MegaMart",
        &[(64.0, 65.0), (63.0, 104.0)],
        &[
            (4.0, 30.0, E),
            (4.0, 47.0, E),
            (4.5, 83.0, E),
            (124.0, 47.0, W),
            (124.0, 83.0, W),
            (124.0, 96.0, W - 0.7),
            (34.0, 125.0, N),
            (66.0, 125.0, N),
            (124.0, 121.0, W),
            (5.0, 125.0, N + 0.65),
            (4.0, 24.5, N),
            (106.0, 25.0, N + 0.55),
        ],
    )
}

fn courtyards() -> MapDef {
    let mut d = Draw::default();
    d.rect(LAWN, 0.0, 0.0, WORLD, WORLD);
    // A ring road, paths to the middle, and the fountain plaza.
    d.rect(ASPHALT, 2.0, 2.0, 124.0, 9.0);
    d.rect(ASPHALT, 2.0, 117.0, 124.0, 9.0);
    d.rect(ASPHALT, 2.0, 2.0, 9.0, 124.0);
    d.rect(ASPHALT, 117.0, 2.0, 9.0, 124.0);
    d.line(YELLOW, (11.0, 6.5), (117.0, 6.5), 0.25, 2.0);
    d.line(YELLOW, (11.0, 121.5), (117.0, 121.5), 0.25, 2.0);
    d.line(YELLOW, (6.5, 11.0), (6.5, 117.0), 0.25, 2.0);
    d.line(YELLOW, (121.5, 11.0), (121.5, 117.0), 0.25, 2.0);
    d.rect(BRICK, 54.0, 15.0, 20.0, 26.0);
    d.rect(BRICK, 54.0, 87.0, 20.0, 26.0);
    d.rect(WALK, 60.0, 11.0, 8.0, 106.0);
    d.rect(WALK, 11.0, 60.0, 106.0, 8.0);
    d.rect(PLAZA, 51.0, 51.0, 26.0, 26.0);
    d.ring(BRICK, 64.0, 64.0, 9.0, 0.8);
    d.ring(BRICK, 64.0, 64.0, 5.0, 0.8);
    d.round("fountain", 2.4, &[(64.0, 64.0)]);
    // Four blocks, each an L around its own yard, opening toward the middle.
    let blocks = [
        (15.0, 15.0, BRICK_WALL, TENNIS),
        (75.0, 15.0, TEAL, POOL),
        (15.0, 75.0, PLUM, SAND),
        (75.0, 75.0, SLATE, COURT),
    ];
    for (x, y, c, floor) in blocks {
        let (west, north) = (x < 64.0, y < 64.0);
        d.rect(WALK, x, y, 38.0, 38.0);
        d.rect(floor, x + 7.0, y + 7.0, 24.0, 24.0);
        d.solid("house", x, if north { y } else { y + 31.0 }, 38.0, 7.0, c, 4.0, if north { 2 } else { 0 });
        d.solid(
            "house",
            if west { x } else { x + 31.0 },
            if north { y + 7.0 } else { y },
            7.0,
            31.0,
            c,
            4.0,
            if west { 1 } else { 3 },
        );
    }
    // Yard floors: tennis, a drained pool, a sandbox yard and a hoops yard.
    d.frame(WHITE, 24.0, 25.0, 20.0, 18.0);
    d.line(WHITE, (34.0, 25.0), (34.0, 43.0), 0.2, 0.0);
    for i in 0..4 {
        let y = 26.0 + i as f64 * 5.0;
        d.line(WHITE, (84.0, y), (104.0, y), 0.25, 0.0);
    }
    d.paint.push(Paint::Disc { c: PLAZA, x: 34.0, y: 94.0, r: 6.0 });
    d.ring(WHITE, 94.0, 94.0, 3.0, 0.2);
    d.line(WHITE, (82.0, 94.0), (106.0, 94.0), 0.2, 0.0);
    d.round("tree", 0.7, &[(34.0, 94.0)]);
    d.solid("block", 26.0, 88.0, 2.5, 2.5, 0xe9b93a, 1.4, 2);
    d.solid("block", 42.0, 98.0, 2.5, 2.5, 0x3f78c9, 1.4, 2);
    d.round("hoop", 0.3, &[(94.0, 83.0), (94.0, 105.0)]);
    // Parking on the ring road, pines in the gardens.
    d.rect(LOT, 20.0, 2.0, 33.0, 9.0);
    d.rect(LOT, 75.0, 117.0, 33.0, 9.0);
    d.bays(20.5, 2.5, 10, &[1, 2, 6, 9], 2);
    d.bays(76.5, 120.5, 10, &[0, 4, 7], 0);
    d.round(
        "pine",
        0.8,
        &[
            (57.0, 20.0),
            (71.0, 20.0),
            (57.0, 36.0),
            (71.0, 36.0),
            (57.0, 92.0),
            (71.0, 92.0),
            (57.0, 108.0),
            (71.0, 108.0),
        ],
    );
    d.round("lamp", 0.3, &[(53.0, 53.0), (75.0, 53.0), (53.0, 75.0), (75.0, 75.0)]);
    for (x, y) in [
        (16.0, 57.0),
        (46.0, 57.0),
        (16.0, 71.0),
        (46.0, 71.0),
        (82.0, 57.0),
        (110.0, 57.0),
        (82.0, 71.0),
        (110.0, 71.0),
    ] {
        d.solid("bench", x, y, 3.0, 1.0, 0, 0.8, 2);
    }
    d.round("snowman", 0.9, &[(64.0, 45.5)]);
    d.solid("bus", 80.0, 3.0, 11.0, 2.8, 0xe9a52f, 2.6, 1);
    d.zone("Tennis Yard", &[(22.0, 22.0, 24.0, 24.0)]);
    d.zone("The Deep End", &[(82.0, 22.0, 24.0, 24.0)]);
    d.zone("Sandbox Yard", &[(22.0, 82.0, 24.0, 24.0)]);
    d.zone("Hoops Yard", &[(82.0, 82.0, 24.0, 24.0)]);
    d.zone("Fountain Plaza", &[(51.0, 51.0, 26.0, 26.0)]);
    d.zone("North Garden", &[(54.0, 15.0, 20.0, 26.0)]);
    d.zone("South Garden", &[(54.0, 87.0, 20.0, 26.0)]);
    d.zone("North Parking", &[(20.0, 7.5, 33.0, 3.5)]);
    d.zone("South Parking", &[(75.0, 117.0, 33.0, 3.5)]);
    d.zone("West Walk", &[(15.0, 60.0, 32.0, 8.0)]);
    d.zone("East Walk", &[(81.0, 60.0, 32.0, 8.0)]);
    d.done(
        "courts-v2",
        "The Courtyards",
        &[(13.0, 56.0), (115.0, 72.0), (64.0, 13.0), (64.0, 115.0)],
        &[
            (5.0, 46.0, E + 0.8),
            (5.0, 64.0, E),
            (5.0, 82.0, E - 0.8),
            (123.0, 46.0, W - 0.8),
            (123.0, 64.0, W),
            (123.0, 82.0, W + 0.8),
            (60.0, 8.0, S),
            (74.0, 8.0, W),
            (68.0, 118.0, E),
            (60.0, 123.0, N),
            (7.0, 9.0, E),
            (121.0, 119.0, W),
        ],
    )
}

pub fn all() -> Vec<MapDef> {
    vec![maple_street(), mega_mart(), courtyards()]
}

/// What a map means to the snow grid.
pub struct Raster {
    /// Cells nothing can drive on or pile on.
    pub solid: Vec<bool>,
    /// Cells that stop thrown snow.
    pub tall: Vec<bool>,
    /// Zone index + 1, or 0.
    pub zone: Vec<u8>,
}

pub fn rasterize(map: &MapDef) -> Raster {
    let mut out = Raster { solid: vec![false; CELLS], tall: vec![false; CELLS], zone: vec![0; CELLS] };
    let each = |x0: f64, y0: f64, x1: f64, y1: f64, f: &mut dyn FnMut(usize, f64, f64)| {
        let lo = |v: f64| (v / CELL).floor().max(0.0) as usize;
        let hi = |v: f64| ((v / CELL).ceil().max(0.0) as usize).min(GRID);
        for cy in lo(y0)..hi(y1) {
            for cx in lo(x0)..hi(x1) {
                f(cy * GRID + cx, (cx as f64 + 0.5) * CELL, (cy as f64 + 0.5) * CELL);
            }
        }
    };
    for s in &map.solids {
        let (x0, y0, x1, y1) =
            if s.w > 0.0 { (s.x, s.y, s.x + s.w, s.y + s.h) } else { (s.x - s.r, s.y - s.r, s.x + s.r, s.y + s.r) };
        each(x0, y0, x1, y1, &mut |i, x, y| {
            if s.contains(x, y) {
                out.solid[i] = true;
                out.tall[i] |= s.stops_snow();
            }
        });
    }
    for (n, z) in map.zones.iter().enumerate() {
        for r in &z.rects {
            let solid = &out.solid;
            let zone = &mut out.zone;
            each(r.x, r.y, r.x + r.w, r.y + r.h, &mut |i, _, _| {
                if !solid[i] {
                    zone[i] = n as u8 + 1;
                }
            });
        }
    }
    out
}
