use super::lot;

/// Abstract for inhabitants of the world.
pub(super) struct Person {
    first_name: String,
    middle_name: String,
    last_name: String,
    age: u8,
    /// TODO: a lot more stats here
    home: lot::Lot,
}

struct Relationship {
    source: Person,
    subjcet: Person,
}