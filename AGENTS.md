# Agent instructions

Read [README.md](README.md) first: it says what Feudum is and where its docs live. Before you design or build a feature, read the design page that covers it.

## Documentation

[docs/README.md](docs/README.md) indexes the documents of the project, and [docs/design/README.md](docs/design/README.md) indexes the design by area. Each index lists its documents as a link with a one-line summary each. The pull request that adds, renames, or removes a document updates its index to match.

## Code

Before you write or review code, read [Code](CONTRIBUTING.md#code) in CONTRIBUTING.md: it holds the checks to run and the rule that keeps each library inside one module.

The maintainer is learning Rust and graphics programming through this project. Explain a new concept before you use it, and keep each pull request to at most one.

## Design pages

The areas of the design are open: the user settles each one, and its name, when its first topic is filed or designed. A design page lives at `docs/design/<area>/<topic>.md`, where `<area>` is the name in its `area: <area>` label, such as `docs/design/world/biomes.md` for `area: world`. The design index links the index of each area, at `docs/design/<area>/README.md`, which lists the area's pages in alphabetical order. The first page of an area adds its index and its line in the design index, which says "No areas yet." while it has none.

## Planned designs

A topic that comes up while designing another and waits for a design of its own is a GitHub issue, not a line in the docs. File it with the `design` and `type: feature` labels and an `area: <area>` label for each area it belongs to. Run `gh label list` first: reuse a label that already covers the topic or area, and create one only when none does, with a kebab-case area name. List the labels you would create in the issue draft, so they are reviewed with it. Wherever a design page names the topic, link to its issue. The pull request that adds the topic's page closes the issue with a `Closes` line and points those links at the new page.

Each new issue joins the [Feudum project](https://github.com/users/NoNamer777/projects/9) with the Triage status and a Priority. Propose the priority in the issue draft: the option whose description fits it, at or below the priority of every issue it builds on. After filing issues, add a Blocked by relationship to each issue for every topic it builds on. Last, since the project sorts by priority, reorder the items within each priority so they run in the order they should be picked up. `gh project` has no command for reordering, so use the `updateProjectV2ItemPosition` GraphQL mutation.

An issue promoted from an idea in Discussions ends its body with a `Refs: <discussion URL>` line, since GitHub has no issue relationship for a discussion.

Picking up an issue moves its project item to the In progress status, alongside the assignment. Picking up a `design` issue also starts a grilling session on its topic, run with the `grilling` skill, before you write any of the page. The user makes every decision of the design, and the page records the answers they settled.

Keep each design session to the topic of its issue. When a question grows too broad to settle within that topic, or leads into another topic or area, leave it unsettled: draft an issue for it as described above, and carry on with the rest of the topic. Wherever the page depends on that question, it links the issue in place of an answer.

## Diagrams and tables

A design page may carry a visual aid, such as a diagram, table, or chart, where it makes the design easier to grasp. Before you add or change one, read [Diagrams and tables](CONTRIBUTING.md#diagrams-and-tables) in CONTRIBUTING.md: it says when a page earns one, which format to pick, and how to check that it renders.
