enum LotCategory {
    Residential,
    Commercial,
    /// TODO: any better?
    Workplace,
}

/// The explicitly lived-in, non-liminal spaces.
pub(super) struct Lot {
    x: u16,
    y: u16,
    width: u8,
    length: u8,
    category: LotCategory,
}

// The world itself that contains all these.
pub(super) struct District {
    width: u16,
    height: u16,
}
