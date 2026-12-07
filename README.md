# Crafted Nation

Augment scrappy citizens, customize high-tech apartments, and navigate daily life on the neon-lit fault line between rival governments and megacorporations.

A life simulation game inspired by The Sims, VA-11 Hall-A, and the world of Mike Pondsmith's Cyberpunk.

## Project status

This is a personal, experimental Rust game development project focused on learning, architectural exploration and systems-driven game design.

Development is intentionally iterative and may involve incomplete features, architectural changes, breaking changes and abandoned experiments.

The repository is publicly accessible for transparency and educational interest, not as a commitment to deliver a finished product.

There is no guaranteed release schedule, stability commitment or support obligation.

Generative AI is used for technical discussion, architectural review and educational assistance, but not for implementing the game's source code. Refer to [AGENTS.md](AGENTS.md) for more.

### Project goals

- Learning, obviously.
- Supporting as many Rust build targets as possible.
- Character depth down to the psychological level.
- *Romance Everyone!*¹
- Emotions that matter.
- A truly open, living neighbourhood in the spirit of The Sims 3.

¹ Consenting adults only, subject to individual preferences and compatibility.

## Get started

Prerequisite: Rust 1.100+

From the repository root:

```
cargo test --workspace
cargo build --workspace
```

### Build targets

As of 2026-12-08, the primary build target is `x86_64-unknown-linux-gnu`. I intend to test `x86_64-pc-windows-gnu` and `wasm32-unknown-unknown` in the short to medium term; my access to other platforms is currently limited.

In line with the aforementioned project goals, I aim to eventually achieve functional builds for every [Rust Tier 1 target with host tools](https://doc.rust-lang.org/rustc/platform-support.html) plus WebAssembly. Simply because I can.

## Contributing

As of 2026-12-08, contributions are closed. Thanks for understanding.

Of course, communication is not forbidden - submit your feedback and/or any bug findings as a GitHub issue.

## Credits

**[RedlinkRider](https://github.com/redlinkrider)** — project author and maintainer.

## License

Crafted Nation is free and open-source software licensed under the [MIT License](LICENSE).

You are free to use, modify, distribute, and redistribute the software under the terms of this license. The software is provided "as is", without warranty of any kind.