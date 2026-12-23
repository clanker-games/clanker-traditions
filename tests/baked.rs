//! `assets/baked.txt` is the light of the meshes and the places there are now.

#[path = "../art/bake.rs"]
mod bake;

#[test]
fn the_baked_light_is_not_old() {
    let kept = include_str!("../assets/baked.txt");
    assert!(
        kept == bake::baked_file(),
        "run `cargo run --release --example bake` and commit assets/baked.txt"
    );
}
