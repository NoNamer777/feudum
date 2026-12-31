//! The game as the player runs it.

mod window;

fn main() -> anyhow::Result<()> {
    window::run("Feudum")
}
