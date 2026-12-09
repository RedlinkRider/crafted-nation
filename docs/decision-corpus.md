# Decision corpus

Because this is primarily a learning project, a lot of details can be lost very easily. I use AI to keep track of these, but not much else. See AGENTS.md for details.

## Technical

- A Relationship describes how a person relates to another.
- Computed Relationships are possible like aunt or grandparent. They may not be statically stored.
- Relationship and Opinion refer to people by ID rather than storing copies of Person.
- A District contains Lots; each Lot contains Floors; each Floor has exactly one TileMap. A Floor may also contain other data.
- Interaction: the initiator must appear in participants, and each person should appear only once.
- Lots are made of Floors, max. 128 underground and 128 above.
- Floors represent standard height (~2.5m) and dimensions equaling the Lot.
- Floors have a Tilemap, representing core collision work and appearance.
- Graphically, every Floor has a single layer of tiles, though I may change my mind.

## Gameplay

- A Person lives on one Lot.
- A Person can own any Lot: zero, one, multiple. The most frequent is one.
- Most Interactions have two people, but can have any.
- By default, people live on the Lot they own, but it may be customizable in the future.
- An Interaction doesn't require participants to be on the same Lot.

## Open technical questions

- Does the District have a separate outdoor TileMap, distinct from the TileMaps belonging to Floors?

## Lore

- The setting is cyberpunk, but not necessarily the bleakest.
