//! The game's `[dependencies]` are `engine`, `serde` and `physics` with its `3d` feature, so game code cannot
//! call another RNG, open a window or play a sound. The rule is the engine's,
//! `engine::manifest::check_dependencies`. Dev-dependencies are not limited.

use engine::manifest::check_dependencies;

#[test]
fn the_game_depends_on_the_engine_s_crates_and_serde_and_nothing_else() {
    if let Err(problems) = check_dependencies(include_str!("../Cargo.toml")) {
        panic!("Cargo.toml: {problems}. Game code uses the engine's types and no other crate.");
    }
}
