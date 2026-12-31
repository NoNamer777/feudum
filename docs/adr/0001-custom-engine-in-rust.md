# Build a custom engine in Rust

Feudum runs on its own engine, written in Rust, because learning how an engine works is a goal of the project. Libraries cover windows and input, graphics card access, physics, sound, and model files. The renderer, terrain, animation, simulation, and networking rules are our own.

## Considered options

The [engine comparison](../research/engine-comparison.md) weighs each option in full.

- **Godot with a C# server:** the comparison's recommendation, and the sooner route to a playable game. It would leave the engine to someone else.
- **Unity or Unreal:** more ready-made terrain or stronger visuals, but both are replacing their foundations.
- **Bevy:** also Rust, but with frequent breaking releases, and again someone else's engine.
- **A custom engine in C#:** closer to TypeScript, and proven by Vintage Story. Rust won for its lack of garbage collection pauses and its strict compiler.

## Consequences

- Rendering, animation, and tools are ours to build, so the first winter comes later.
- Photorealism has to be earned step by step, without an engine that provides it.
- The server and client share one language and one simulation.
