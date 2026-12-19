//! Player names are picked from these lists, never typed, so there is nothing to moderate.

pub const FIRST: [&str; 32] = [
    "Frosty",
    "Salty",
    "Slushy",
    "Icy",
    "Flurry",
    "Sleety",
    "Chilly",
    "Drifty",
    "Powder",
    "Nippy",
    "Blizzard",
    "Wooly",
    "Mittens",
    "Shovelin",
    "Plowin",
    "Snowbank",
    "Gusty",
    "Frozen",
    "Two-Stroke",
    "Full-Throttle",
    "Subzero",
    "Parka",
    "Black Ice",
    "Snow Day",
    "Cocoa",
    "Icicle",
    "Tundra",
    "Windchill",
    "Rock Salt",
    "Overtime",
    "Early Bird",
    "Big",
];
pub const LAST: [&str; 32] = [
    "Gary", "Deb", "Doug", "Linda", "Carl", "Murph", "Barb", "Gus", "Peggy", "Earl", "Dot", "Walt", "Marge", "Hank",
    "Bev", "Lou", "Roz", "Stan", "Fern", "Ole", "Lena", "Sven", "Trudy", "Ralph", "Inga", "Chuck", "Wanda", "Norm",
    "Edna", "Vern", "Gail", "Mel",
];

/// The name for a number: any u16 is a name.
pub fn name(n: u16) -> String {
    format!("{} {}", FIRST[n as usize % FIRST.len()], LAST[(n as usize / FIRST.len()) % LAST.len()])
}
