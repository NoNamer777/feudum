# Engine comparison

What to build Feudum on, compared against the [vision](../vision.md). Researched on December 31, 2026; versions and prices are from that day.

> [!NOTE]
> The decision went another way: Feudum builds [a custom engine in Rust](../adr/0001-custom-engine-in-rust.md). This page keeps the research as it stood before that decision. It also predates the vision's move to photorealism, so its ratings assume a stylized look.

## Conclusion

**Recommendation: Godot 4.8 with C# for the client, and an authoritative server written as a plain .NET program that never references Godot.** The server owns the terrain, the villagers, and the saved world. Godot draws the world, plays sound and animation, and takes input.

This is a middle path between an existing engine and a custom one. You write the parts that make Feudum unusual, and leave rendering, animation, asset import, and tools to Godot.

Three findings decide it:

1. **No option ships the hard part finished.** I found no terrain solution documented to cover smooth digging, synced edits, late joiners, and walkable paths after a dig. You will own much of the terrain code on every option.
2. **The simulation gains most from having no engine in it.** A plain .NET library can run a village through a winter in a test, without a window. It also runs headless for a hosted world.
3. **The engine then becomes the replaceable part.** If Godot fails a test below, the server, simulation, and terrain data survive a move to another C# engine. Rendering, UI, and scenes do not.

### What it hinges on

- Godot must display and collide with terrain that C# code generates and changes, without visible stutter. This is untested, and no shipped Godot game that I could verify does it at this scale.
- You accept writing the terrain mesher, edit sync, and save format yourself. That suits "from the ground up", but it is the largest single piece of work.
- You are willing to learn C#. It is closer to TypeScript than Rust or C++ is: classes, generics, `async`, and garbage collection carry over (my judgment).

### What would change it

Each row names a finding or preference that would overturn the recommendation.

| If this turns out to be true                                 | Then choose                                               |
|:-------------------------------------------------------------|:----------------------------------------------------------|
| Godot fails the digging test, and the cause is Godot         | Unity 7 once stable, or Stride, with the same .NET core   |
| Buying terrain matters more than owning it                   | Unity with Voxel Play 4, after testing its smooth digging |
| You want to learn Rust, and accept regular engine migrations | Bevy                                                      |
| Building the engine is itself part of the fun                | A custom engine in C#, with the same .NET core            |
| Realistic, high-end visuals become the priority              | Unreal, but only after UE6 settles                        |

## Comparison

The table summarizes the option sections below, which carry the sources. Ratings are my judgment for this game and this developer, not general verdicts.

| Criterion                          | Godot + .NET server  | Unity                   | Unreal                  | Bevy                      | Custom                 |
|:-----------------------------------|:---------------------|:------------------------|:------------------------|:--------------------------|:-----------------------|
| Smooth digging, ready-made         | Partial: godot_voxel | Best: Voxel Play 4      | Partial: Voxel Plugin 2 | Partial: bevy_voxel_world | None                   |
| Synced edits and late joiners      | Build it             | Build it on given hooks | Build it                | Partly provided           | Build it               |
| Paths after digging                | Build with DotRecast | Built in, or add-on     | Built in                | Build with Rerecast       | Build with Recast      |
| Characters and assets              | Good                 | Strong                  | Strongest               | Basic                     | Build it               |
| Headless server                    | Natural: plain .NET  | Supported               | Supported, heavy setup  | Natural                   | Natural                |
| Simulation tested without graphics | Natural              | Possible, with older C# | Possible, in C++        | Natural                   | Natural                |
| Cost for a free game               | Free                 | Free, plus add-on       | Free, plus add-on       | Free                      | Free                   |
| Risk of changing terms             | Very low             | Moderate                | Moderate                | Very low                  | None                   |
| Step from TypeScript               | Moderate: C#         | Moderate: C#            | Large: C++              | Large: Rust               | Moderate to large      |
| Fit with coding agents             | Good                 | Fair                    | Weak                    | Very good                 | Very good              |
| Stability over years               | Good                 | Runtime change in 2027  | Major break with UE6    | Weak: frequent breaks     | Yours to keep          |
| Closest verified precedent         | None found           | Eco                     | Astroneer               | None found                | Vintage Story, Veloren |

Two criteria barely separate the options. **Modular building** needs your own snapping, support, and ownership rules everywhere. **Villagers** need your own simulation everywhere, since engines supply pathfinding and animation, not households.

## What Horizon shows

Horizon is evidence that a Rust game can run well, not that Rust alone makes it fast. The [linked repository](https://github.com/unitycoder/mc-rust) is a fork; [the active project](https://github.com/horizon-rust/horizon) lives elsewhere.

All figures here are **self-reported by the project**:

- **Client:** 1,207 frames per second against 1,031 for the Java game at 32 chunks, and 3,289 against 2,437 at 8 chunks ([README of the fork](https://github.com/unitycoder/mc-rust#performance)). That is 17% and 35% more, on a Ryzen 7 9800X3D and an RTX 5080 at 1280x720. The slowest 1% of frames gains more: 333 against 176 at 32 chunks.
- **Server:** at 50 bots, Paper (Java) takes 28.0 ms per tick, Horizon 26.7 ms, and unmodified Java 47.7 ms ([server benchmarks](https://github.com/horizon-rust/horizon/blob/main/docs/performance/server-benchmarks.md)). At 100 bots, only the two Rust servers hold full speed.
- **Memory:** both Rust servers use roughly a quarter of what the Java servers do. The Java servers ran with a fixed 4 GB heap, so the benchmark says their figures show the memory they were given more than what they need.

My reading is that design explains much of the gap. Paper nearly matches Horizon at 50 bots in the same language as the slower original. Horizon also generates new terrain 1.9 times as fast as Pumpkin, which is also Rust. The clearest gain of the Rust servers here is behavior under the heaviest load.

The benchmark compares two versions of a block game. It says nothing about smooth terrain or hundreds of villagers. One other fact is useful: the project says [most of its code is written by AI agents](https://github.com/horizon-rust/horizon/blob/main/docs/how-horizon-is-built.md), checked by automated comparisons with the original. Feudum has no original to compare against, so it needs its own tests.

## Existing engines

### Godot

Current version: [4.8, released December 10, 2026](https://github.com/godotengine/godot/releases/tag/4.8-stable).

**Pros**

- **License:** MIT. The [only requirement](https://docs.godotengine.org/en/stable/about/complying_with_licenses.html) is including the license text. There is no fee, and an MIT release you already have stays usable whatever happens later.
- **Shared runtime:** Godot 4.8 [requires .NET 10](https://godotengine.org/releases/4.8/), so client and server can share one modern library. .NET 10 is [supported until November 2028](https://dotnet.microsoft.com/en-us/platform/support/policy/dotnet-core).
- **Fits agents:** scenes are [mostly human-readable text](https://docs.godotengine.org/en/stable/engine_details/file_formats/tscn.html), and [building, exporting, and headless runs](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html) work from the command line.
- **Stable enough:** minor versions arrive [two or three times a year](https://docs.godotengine.org/en/stable/about/release_policy.html) and aim not to break most projects.
- **Physics:** Jolt is [the default for new 3D projects](https://godotengine.org/releases/4.6/) since 4.6.
- **Assets:** it imports [glTF, and Blender files directly](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/available_formats.html).

**Cons**

- **Terrain add-on falls short.** [godot_voxel](https://github.com/Zylann/godot_voxel) is free (MIT), active ([1.7, August 2026](https://github.com/Zylann/godot_voxel/releases/tag/v1.7)), and does smooth digging. But:
  - Its [multiplayer](https://github.com/Zylann/godot_voxel/blob/master/doc/source/multiplayer.md) is "still very experimental". The terrain type with distance detail, `VoxelLodTerrain`, has no multiplayer support.
  - Its [navigation page](https://github.com/Zylann/godot_voxel/blob/master/doc/source/navigation.md) says there is "no general solution for dynamic voxel terrain".
  - Its [C# support](https://github.com/Zylann/godot_voxel/blob/master/doc/source/getting_the_module.md#c-support) needs either a custom engine build or slow, untyped calls.
  - One person wrote [nearly all of it](https://github.com/Zylann/godot_voxel/graphs/contributors).
- **C# has a toll at the border.** Passing arrays to the engine is [relatively expensive](https://docs.godotengine.org/en/stable/tutorials/scripting/c_sharp/c_sharp_basics.html), and terrain meshes are arrays.
- **Built-in navigation struggles with edits.** Reading the scene's geometry [always happens on the main thread](https://docs.godotengine.org/en/stable/tutorials/navigation/navigation_using_navigationmeshes.html), although supplying the data yourself avoids that. The recommended design does navigation in the server instead.
- **No precedent found.** I could not verify any shipped, diggable multiplayer game made with Godot.

**You build:** terrain, edit sync, saves, server navigation, server-side movement and collision, and the network protocol. Libraries cover parts of this, as [the recommended design](#the-recommended-design) lists.

### Unity

Current version: [6.7 LTS, announced December 9, 2026](https://unity.com/blog/unity-6.7-lts-is-now-available), with two years of support.

**Pros**

- **Closest ready-made terrain:** [Voxel Play 4](https://kronnect.com/docs/voxel-play-4/introduction/) includes its C# source and an integration for the Mirror networking library.
  - It has [smooth terrain](https://kronnect.com/docs/voxel-play-4/smooth-terrain/), a [server mode without rendering](https://kronnect.com/docs/voxel-play-4/environment-options/), and [pathfinding that reacts to edits](https://kronnect.com/docs/voxel-play-4/native-pathfinding/).
  - It [lists at €138](https://assetstore.unity.com/packages/tools/game-toolkits/voxel-play-4-391842), and was on sale for €69.
- **Dynamic navigation:** navigation data can be [rebuilt in the background](https://docs.unity.com/en-us/engine/current/script-reference/unityengine/ai/navmeshbuilder/updatenavmeshdataasync), limited to the changed portions.
- **Server builds:** there is a [dedicated server target](https://docs.unity.com/en-us/engine/6000.7/manual/platform-specific/dedicated-server/introduction) for Windows, Linux, and macOS.
- **Fits agents:** scenes can be [stored as text](https://docs.unity3d.com/6000.4/Documentation/Manual/TextSceneFormat.html), and [tests run from the command line](https://docs.unity3d.com/6000.3/Documentation/Manual/test-framework/run-tests-from-command-line.html).
- **Precedent:** Eco uses the split recommended here. Its [mod kit](https://github.com/StrangeLoopGames/EcoModKit/tree/master/Examples) has a Unity client project beside separate C# server code. Players can [host their own worlds](https://store.steampowered.com/app/382310/Eco/).

**Cons**

- **Bad moment to start.** Unity 6.7 is [the last version on its old Mono runtime](https://discussions.unity.com/t/coreclr-scripting-and-serialization-update-june-2026/1723299). Unity 7 replaces it, and is [due in early 2027](https://unity.com/blog/unity-6.7-lts-is-now-available).
- **Older C# until then.** Unity 6.7 stays on [.NET Standard 2.1 and C# 9](https://discussions.unity.com/t/coreclr-scripting-and-serialization-update-june-2026/1723299). A shared library would have to stay within that.
- **Terms have changed before.** Unity introduced a per-install fee, then [canceled it for games in September 2024](https://unity.com/blog/unity-is-canceling-the-runtime-fee). It now promises that you can keep a version under the terms you accepted. The engine remains closed source.
- **Gaps in Voxel Play 4.** Its [multiplayer page](https://kronnect.com/docs/voxel-play-4/multiplayer-api/) gives you chunk data to send, and leaves the sending and late joiners to you. The smooth terrain page does not mention collision or servers.

**Cost:** [Unity Personal is free](https://unity.com/products/pricing-updates) for hobbyists who make under $200,000 a year from Unity.

**You build:** the simulation, saves, terrain sync, and late joining, plus the terrain itself if Voxel Play 4 does not fit.

### Unreal

Current version: [5.9, December 2026](https://forums.unrealengine.com/t/unreal-engine-5-9-released/2880274).

**Pros**

- **Strongest visuals** and character tools out of the box (my judgment), with [source access and wider sharing rights](https://www.unrealengine.com/news/whats-changing-in-the-unreal-engine-eula-with-5-9) since 5.9.
- **Closest smooth-digging precedent:** Astroneer runs on [Unreal Engine 4 with a strict server-client model](https://blog.astroneer.space/p/day-1-multiplayer-and-beyond/). It [stores density per voxel and rebuilds only the chunk that changed](https://www.gamedeveloper.com/design/what-i-astroneer-i-s-devs-learned-while-leaving-early-access).
- **Navigation around agents:** [navigation invokers](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-navigation-invokers-in-unreal-engine) build walkable areas at runtime, near the characters that need them.

**Cons**

- **The foundation is being replaced.** Epic targets early access to UE6 [at the end of 2027](https://www.unrealengine.com/news/the-road-to-ue-6). It [will not include Blueprints or the Actor framework](https://www.unrealengine.com/news/an-update-on-blueprints-and-the-path-to-ue6), which UE5 gameplay is built on. A long hobby project would face a rewrite or stay on UE5.
- **Terrain add-on is not ready for this.** [Voxel Plugin 2](https://docs.voxelplugin.com/) costs [$349](https://docs.voxelplugin.com/resources/licensing), is in active development, and supports only Unreal 5.6 and 5.7. Runtime digging is [experimental, does not replicate, and has no easy way to update late joiners](https://docs.voxelplugin.com/knowledgebase/blueprints/runtime-edits-and-sculpting).
- **Heaviest workflow.** A dedicated server needs [a source build and a C++ project](https://dev.epicgames.com/documentation/unreal-engine/setting-up-dedicated-servers-in-unreal-engine?lang=en-US). Most assets are binary files, which agents cannot read or edit directly (from general knowledge, not checked).
- **Hosting cost warning:** Astroneer's developers reported "a tremendous CPU load" on the host, growing with each player, at a launch limit of four.

**Cost:** nothing for a free game. The royalty is [5% above $1 million in lifetime revenue per product](https://www.unrealengine.com/license).

**You build:** terrain sync and late joining, and the simulation. Keeping that simulation outside the engine means plain C++.

## Code-first frameworks

### Bevy

Current version: [0.20.1, October 2026](https://github.com/bevyengine/bevy/releases/tag/v0.20.1). License: MIT or Apache 2.0.

**Pros**

- **One language throughout.** Client, server, and simulation are all Rust, and [running without a window](https://github.com/bevyengine/bevy/blob/main/examples/app/headless.rs) is a supported setup.
- **Everything is code,** which suits agents, and Rust's compiler rejects many mistakes before the game runs.
- **Promising parts:** [bevy_voxel_world](https://github.com/splashdust/bevy_voxel_world) stores edits, sends them as deltas, and lets a client request everything it missed. A smooth terrain example is included.
- [Lightyear](https://github.com/cBournhonesque/lightyear) and [Replicon](https://github.com/simgine/bevy_replicon) cover networking, and [Rerecast](https://github.com/janhohenheim/rerecast) covers navigation meshes.

**Cons**

- **Its own guide warns against it here.** Bevy says [important features are missing](https://bevy.org/learn/quick-start/introduction/), breaking releases come about every three months, and Godot is the more complete and stable choice.
- **Migrations are real work.** 2026 brought [0.18, 0.19, and 0.20](https://github.com/bevyengine/bevy/releases). Each add-on must also catch up every time.
- **No official editor.** In August 2026 the team called it ["very, very close"](https://bevy.org/news/bevys-sixth-birthday/), but had not shipped one. The same post calls the project "drastically underfunded".
- **No precedent found.** None of the released games in that post is described as a diggable multiplayer world.
- **Biggest language jump** from TypeScript, because of ownership and borrowing (my judgment).

**You build:** terrain collision and navigation, content tools, and the simulation, plus upkeep at each release.

### Other frameworks

These are the other options I considered, with a verdict for each.

| Option                                                                                                              | Verdict            | Why                                                                                                                                                                                                                                                                   |
|:--------------------------------------------------------------------------------------------------------------------|:-------------------|:----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| [Stride](https://github.com/stride3d/stride) 4.4                                                                    | Fallback           | MIT, C#, an editor, and a command-line tool. It could reuse the .NET core. The one game I checked, [Distant Worlds 2](https://github.com/stride3d/stride-docs/blob/master/en/community-resources/games-and-demos.md), is a space strategy game, not a diggable world. |
| [Fyrox](https://github.com/FyroxEngine/Fyrox) 1.0                                                                   | Not now            | MIT, Rust, and an editor. It reached 1.0 in March 2026, but I found no terrain or multiplayer precedent for this kind of game.                                                                                                                                        |
| [MonoGame](https://github.com/MonoGame/MonoGame) 3.8                                                                | Custom engine base | It says it ["isn't quite an engine itself"](https://docs.monogame.net/articles/). You would write the 3D renderer and tools.                                                                                                                                          |
| [Three.js](https://github.com/mrdoob/three.js) or [Babylon.js](https://github.com/BabylonJS/Babylon.js) in Electron | Not recommended    | It keeps your TypeScript, and [navigation libraries exist](https://github.com/isaac-mason/recast-navigation-js). I expect the heavy terrain and villager work to end up in worker threads or WebAssembly, which removes much of that gain (untested).                 |

## Custom engine

Two realistic routes exist. In C#, [OpenTK](https://github.com/opentk/opentk) or [Silk.NET](https://github.com/dotnet/Silk.NET) reaches the GPU. In Rust, [wgpu](https://github.com/gfx-rs/wgpu) does. [Jolt](https://github.com/jrouwe/JoltPhysics) and [Recast](https://github.com/recastnavigation/recastnavigation) cover physics and navigation.

**Pros**

- **Best precedents,** all diggable multiplayer worlds:
  - **Vintage Story** has a [custom engine in C#](https://www.vintagestory.at/presskit.html/). One programmer [started it in February 2016](https://www.vintagestory.at/aboutus.html/), and a creative mode went on early access that September. The team had 23 developers by August 2025.
  - **Veloren** has its own engine in Rust. The team says an existing engine offered it ["relatively few advantages"](https://wiki.veloren.net/wiki/FAQ). Its [repository](https://github.com/veloren/veloren) separates client, server, and world simulation (`rtsim`).
  - **Enshrouded** uses an engine built [mainly for its voxel world](https://mein-mmo.de/en/enshrouded-dcp-interview-antony-christoulakis,1475032), for [up to 16 players](https://enshrouded.com/en-US/faq).
- **Full control** of terrain, memory, and release timing. No engine vendor can change the terms.
- **Ideal for tests and agents,** since everything is code.

**Cons**

- **You also build what players expect but never praise:** lighting, shadows, animation blending, asset import, UI, audio, input, and support for many graphics cards.
- **You build your own tools** for placing and inspecting content.
- **Libraries still move:** wgpu [ships a breaking release every three months](https://github.com/gfx-rs/wgpu).
- **Precedents had more hands.** Vintage Story grew to a team, Veloren has many contributors, and Enshrouded comes from a studio.

With no cap on effort this is possible. It delays the question that matters most in the vision: whether getting five people through a winter is satisfying. The recommended design leaves it open, because the server would not change.

## The recommended design

This table shows where each part of the game would live, and which libraries could carry it.

| Part                                             | Where it lives             | Built from                                                                                                                  |
|:-------------------------------------------------|:---------------------------|:----------------------------------------------------------------------------------------------------------------------------|
| Villagers, needs, families, time, and saves      | .NET library               | Your own code, tested with `dotnet test`                                                                                    |
| Terrain data, edits, and surface generation      | .NET library, used by both | Your own code, with the MIT-licensed [Transvoxel tables](https://github.com/EricLengyel/Transvoxel) as an option            |
| Walkable paths, rebuilt per tile after a dig     | Server                     | [DotRecast](https://github.com/ikpil/DotRecast), a C# port of Recast (Zlib license)                                         |
| Movement and collision that the server can trust | Server                     | [BepuPhysics](https://github.com/bepu/bepuphysics2) (C#) or [Jolt bindings](https://github.com/amerkoleci/JoltPhysicsSharp) |
| Messages between client and server               | Both                       | [LiteNetLib](https://github.com/RevenantX/LiteNetLib) (MIT), or an alternative                                              |
| Rendering, animation, sound, UI, and input       | Godot client               | Godot                                                                                                                       |

Three rules keep the engine replaceable (all my inference):

- No Godot type appears in the shared libraries.
- Single-player starts the same server on the player's own machine, so there is one code path.
- The simulation runs at two levels of detail: full near players, and coarse elsewhere and during a slept night.

The cost is real. Godot's own multiplayer, physics, and navigation go largely unused on the server, and movement prediction on the client becomes your code.

## Riskiest unknowns

Each test is small, and its pass mark is a proposal for you to adjust. Run them in this order. Only the first and the last test the engine; the rest hold for any C# option.

### 1. Can two players dig the same smooth hill?

**Test:** one .NET console server and two Godot clients share a small patch of plain terrain. Both players dig a tunnel in the same spot and walk through it. A third client joins afterward.

**Pass:** all three see and collide with the same tunnel, the server agrees, and no dig causes a frame longer than 16.7 ms on your target PC.

**If it fails:** profile first. Move only the mesh generation to native code if C# is the cause. Repeat the client in Stride or Unity if Godot is.

### 2. Do villagers find their way after a dig?

**Test:** in a console program, 500 agents walk between points on generated terrain. Cut a trench across their route every few seconds, then add a bridge.

**Pass:** affected agents reroute within a second, and rebuilding never blocks the simulation.

**If it fails:** use a coarser grid for distant travel, and detailed navigation only near players.

### 3. Can several villages live, and sleep, fast enough?

**Test:** simulate three villages of 500 people with simple needs, jobs, and travel, without graphics. Run a normal day, then a night in fast-forward.

**Pass:** normal play uses less than half of one core. A night finishes in 15 seconds with the same meals eaten and deaths as at normal speed, within a set margin.

The vision sets no night length. If a third of the 40-minute day is night, 15 seconds means running about 53 times faster. Walking every path at that speed is unlikely to work, so the coarse level of detail matters early.

### 4. Can a player's PC host 50 people?

**Test:** connect 50 scripted clients that walk and dig, half of them in different places.

**Pass:** the server holds its tick rate, and upload stays within an ordinary home connection. Measure both, since smooth terrain sends more data per edit than blocks may.

**If it fails:** lower the default player limit, or recommend a rented server above it. The vision's range starts at five.

### 5. Does it look right?

**Test:** import one animated villager from Blender. Show 100 copies on lit, textured terrain, with a modular house, in first and third person.

**Pass:** you like it, and it holds 60 frames per second.

**If it fails:** decide whether style or engine is the limit. Only the second is a reason to switch.

## What I could not verify

- **Pages that blocked automated reading.** The Unreal license, release, and roadmap pages, and Unity's forum posts, returned errors. Their claims here come from search extracts of those official pages, so read the originals before relying on them.
- **7 Days to Die.** Steam describes a ["fully destructible and moldable world"](https://store.steampowered.com/app/251570/7_Days_to_Die/) with dedicated servers. I found no official page confirming that it uses Unity.
- **Voxel Play 4.** I found no documentation on late joining, smooth collision on a server, or how a dug hole looks.
- **Precedents.** "None found" for Godot and Bevy means my searches found none, not that none exist.
- **Performance.** No source covers Feudum's mix of digging, villagers, and players on any option. Only the tests above settle that.
