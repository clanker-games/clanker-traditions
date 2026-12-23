//! Writes `assets/baked.txt`: `cargo run --release --example bake`, after
//! `python3 art/make_assets.py` or a change to where scenery stands.

#[path = "../art/bake.rs"]
mod bake;

fn main() {
    let text = bake::baked_file();
    std::fs::write("assets/baked.txt", &text).expect("assets/baked.txt");
    println!("assets/baked.txt: {} meshes", text.lines().count() - 2);
}
