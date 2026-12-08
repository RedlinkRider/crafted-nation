use std::collections::BTreeSet;

use crate::person::PersonId;

pub(super) struct LotId(usize);

enum LotCategory {
    /// TODO: any extra?
    Residential,
    Community,
}

struct Tile {
    /// TODO: proper tileset
    tileset: u8,
    value: u8,
}

struct TileMapId(usize);

struct TileMap {
    id: TileMapId,
    width: u8,
    length: u8,
    tiles: BTreeSet<Tile>,
}

struct Floor {
    // TODO: width/length where
    tilemap: TileMapId,
    level: i8,
}

/// The explicitly lived-in, non-liminal spaces.
pub(super) struct Lot {
    id: LotId,
    x: u16,
    y: u16,
    width: u8,
    length: u8,
    category: LotCategory,
    /// max: u8
    floors: Vec<Floor>,
    /// TODO: some storage format
    owners: Vec<PersonId>,
    residents: Vec<PersonId>,
}

// The world itself that contains all these.
pub(super) struct District {
    width: u16,
    height: u16,
    /// TODO: do we want to actually include lots here?
    lots: Vec<Lot>,
}
