pub(super) struct PersonId(usize);

/// Abstract for inhabitants of the world.
pub(super) struct Person {
    /// TODO: a lot more stats here
    id: PersonId,
    first_name: String,
    middle_name: String,
    last_name: String,
    age: u8,
}

enum RelationshipStatus {
    Stranger,
    Sibling,
    Spouse,
    Other
}

struct Relationship {
    person_a: PersonId,
    person_b: PersonId,
    status: RelationshipStatus,
}

pub(super) struct OpinionId(usize);

/// How a person feels about another person.
struct Opinion {
    id: OpinionId,
    source: PersonId,
    target: PersonId,
}

pub(super) struct InteractionId(usize);
struct Interaction {
    id: InteractionId,
    initiator: PersonId,
    /// multiple but usually two
    participants: Vec<PersonId>,
}