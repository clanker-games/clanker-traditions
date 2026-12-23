//! Draws solids of the assets folder side by side, to look at while changing
//! `art/`: `cargo run --release --example gallery -- OUT.png [DEGREES] NAME...`.
//! `seat_N` is a whole player. The files are read as it runs, so a change to a
//! mesh needs no build.

use engine::assets::{AssetFile, Assets};
use engine::prelude::*;
use traditions::figure::{Arms, Figure};

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let out = args.next().expect("a file to write");
    let turn: f32 = args
        .next_if(|arg| arg.parse::<f32>().is_ok())
        .map_or(-60.0, |arg| arg.parse().unwrap());
    let names: Vec<&'static str> = args.map(|name| &*name.leak()).collect();
    let mut files = Vec::new();
    for entry in std::fs::read_dir("assets").expect("the assets folder") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if name.ends_with(".mesh") || name == "palette.txt" {
            files.push((name, std::fs::read(&path).unwrap()));
        }
    }
    let files: Vec<AssetFile> = files
        .iter()
        .map(|(name, bytes)| AssetFile { name, bytes })
        .collect();
    let assets = Assets::load(&files).unwrap_or_else(|errors| panic!("{errors}"));
    let mut sizes = Vec::new();
    for &name in &names {
        let (mut low, mut high) = (vec3(1e9, 1e9, 1e9), vec3(-1e9, -1e9, -1e9));
        if name.starts_with("seat_") {
            (low, high) = (vec3(-9.0, -9.0, 0.0), vec3(9.0, 9.0, 27.0));
        } else {
            let mesh = assets
                .mesh(name)
                .unwrap_or_else(|| panic!("no mesh {name}"));
            for corner in mesh.corners() {
                low = vec3(
                    low.x.min(corner.x),
                    low.y.min(corner.y),
                    low.z.min(corner.height),
                );
                high = vec3(
                    high.x.max(corner.x),
                    high.y.max(corner.y),
                    high.z.max(corner.height),
                );
            }
        }
        sizes.push((low, high));
    }
    let size = (1600u32, 900u32);
    let columns = (names.len() as f32 * 1.7).sqrt().ceil().max(1.0) as usize;
    let reach = sizes
        .iter()
        .map(|(a, b)| (*b - *a).length())
        .fold(0.0f32, f32::max)
        * 1.02;
    let rows = names.len().div_ceil(columns);
    let mut d = DrawList::new();
    let middle = vec3(
        (columns as f32 - 1.0) * reach / 2.0,
        (rows as f32 - 1.0) * reach * 0.62,
        0.0,
    );
    let high = (rows as f32 * reach * 0.85).max(columns as f32 * reach * 9.0 / 16.0) * 1.05;
    let eye = middle + vec3(0.0, 1.0, 0.72) * 2000.0;
    d.scene(Camera3::look(eye, middle).height(high))
        .light(vec3(-0.35, 0.55, 0.76))
        .shadows(1000.0)
        .soft()
        .tint(Color::rgba(255, 214, 150, 40), Color::rgba(56, 84, 170, 40))
        .sky(Color::hex(0xb9c6d6), Color::hex(0xb9c6d6));
    d.block(
        middle + vec3(0.0, 0.0, -1.0),
        vec3(6000.0, 6000.0, 2.0),
        Color::hex(0x9fb0a0),
    )
    .tag("floor", 0);
    for (at, (&name, (low, high))) in names.iter().zip(&sizes).enumerate() {
        let spot = vec3(
            (at % columns) as f32 * reach,
            (at / columns) as f32 * reach * 1.24,
            0.0,
        );
        let angle = turn.to_radians();
        if let Some(seat) = name.strip_prefix("seat_") {
            let seat: usize = seat.parse().unwrap();
            let mut figure = Figure::new(seat, spot, -angle);
            figure.legs = seat as f32 * 3.0;
            figure.arms = [Arms::Swing, Arms::Up, Arms::Out, Arms::Ahead][seat / 2];
            figure.draw(&mut d);
            continue;
        }
        let turned = Turn3::about_z(-angle);
        let center = turned.apply(vec3((low.x + high.x) / 2.0, (low.y + high.y) / 2.0, 0.0));
        d.solid(name, spot + vec3(-center.x, -center.y, -low.z))
            .orient(turned)
            .tag("solid", at as u32);
    }
    d.end_scene();
    rasterize_at(&d, &assets, size, Overlay::Off)
        .write_png(&out, 1)
        .unwrap();
}
