# Feudum

A game about living as a lord in a believable medieval world: building a village from a handful of settlers, and leaving behind a family whose story outlasts you.

The name comes from *feudum*, the medieval Latin word for a fief and the root of "feudal".

> [!NOTE]
> Feudum is in early development: its design is just starting, and the game opens an empty window so far.

## Documentation

The [docs](docs/README.md) index all of Feudum's documentation, including its design and the decisions behind it.

## Running the game

Feudum runs on Windows. You need [Rust](https://rust-lang.org/tools/install/) with [Microsoft's C++ build tools](https://rust-lang.github.io/rustup/installation/windows-msvc.html). Then start the game from the root of the repository:

```shell
cargo run
```

The first run installs the Rust version that [rust-toolchain.toml](rust-toolchain.toml) pins. With [mise](https://mise.jdx.dev/lang/rust.html), run `mise exec -- cargo run` instead.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to suggest ideas, ask questions, and fix the docs, and which rules the code follows.

## License

Feudum is not open source for now: all rights are reserved, as [LICENSE](LICENSE) explains. To ask for permission, post in [Q&A](https://github.com/NoNamer777/feudum/discussions/categories/q-a).
