//! Works out how much of the sky each face of the scenery sees, for
//! `assets/baked.txt`: the ground is darker under a tree, a wall under its
//! eaves and a face under a hat. `examples/bake.rs` writes the file and
//! `tests/baked.rs` fails when it is old.

use engine::assets::{AssetFile, Assets};
use engine::bake::{Bake, BakedThing, bake, baked_text};
use engine::prelude::*;
use traditions::figure::{Body, Stance};
use traditions::rounds::{CARDS, Round};
use traditions::{SEATS, Screen, Tuning, World};

/// Tags of what moves: it neither darkens what it stands on nor takes the
/// light of where it happens to be.
const MOVES: [&str; 25] = [
    "player", "roller", "swimmer", "ring", "fx", "fan", "confetti", "river", "canal", "foam",
    "streak", "ripple", "arrow", "wake", "drop", "pole", "log", "cloud", "duck", "petal", "flake",
    "tile", "snake", "sled", "plank",
];

pub fn baked_file() -> String {
    // Without the old light, which may be of older meshes.
    let files: Vec<AssetFile<'static>> = (World::ASSETS.iter())
        .filter(|file| file.name.ends_with(".mesh") || file.name == "palette.txt")
        .map(|file| AssetFile {
            name: file.name,
            bytes: file.bytes,
        })
        .collect();
    let assets = Assets::load(&files).unwrap_or_else(|errors| panic!("{errors}"));
    let mut lists: Vec<(DrawList, f32)> = scenes().iter().map(|list| (still(list), 36.0)).collect();
    // A player on their own, each with their hat, and what else moves.
    for seat in 0..SEATS + 2 {
        let mut list = DrawList::new();
        open(&mut list);
        let mut stance = Stance::new(seat % SEATS, Vec3::ZERO, 0.0);
        stance.shirt = Some(seat);
        Body::new(&stance).draw(&mut list, &stance);
        list.end_scene();
        lists.push((list, 14.0));
    }
    for name in [
        "sled", "clog_0", "clog_1", "fan_0", "fan_1", "fan_2", "fan_3", "fan_4", "fan_5",
    ] {
        let mut list = DrawList::new();
        open(&mut list);
        list.solid(name, Vec3::ZERO).tag("alone", 0);
        list.end_scene();
        lists.push((list, 14.0));
    }
    let found: Vec<Vec<BakedThing>> = std::thread::scope(|scope| {
        let runs: Vec<_> = (lists.iter())
            .map(|(list, reach)| {
                let (assets, reach) = (&assets, *reach);
                scope.spawn(move || bake(list, assets, &Bake { reach, lines: 24 }))
            })
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let things: Vec<BakedThing> = found.into_iter().flatten().collect();
    let mut text = String::from(
        "# How much of the sky each face sees. Written by\n\
         # `cargo run --release --example bake`: run it when a mesh or a place changes.\n",
    );
    text.push_str(&baked_text(&things));
    text
}

fn open(list: &mut DrawList) {
    list.scene(Camera3::look(vec3(0.0, 100.0, 100.0), Vec3::ZERO));
}

/// Every round as it begins, and those that go somewhere all along the way.
fn scenes() -> Vec<DrawList> {
    let drawn = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list
    };
    let mut lists = vec![drawn(&World::new(1, Tuning::default()))];
    for card in &CARDS {
        let mut world = World::new(
            1,
            Tuning {
                start: card.id.to_string(),
                ..Tuning::default()
            },
        );
        lists.push(drawn(&world));
        for part in 1..4 {
            let Screen::Round(round) = &mut world.screen else {
                unreachable!()
            };
            let share = part as f32 / 3.0;
            match round {
                Round::CanalPoles(round) => round.eye = 1080.0 * share,
                Round::ClogRace(round) => round.eye = 1300.0 * share,
                Round::HakaPei(round) => round.eye.y = 4100.0 * share,
                _ => break,
            }
            lists.push(drawn(&world));
        }
    }
    lists
}

/// The list's scene with only what stands still.
fn still(list: &DrawList) -> DrawList {
    let mut out = DrawList::new();
    open(&mut out);
    for command in list.commands() {
        let Some(tag) = command.tag.filter(|tag| !MOVES.contains(&tag.kind)) else {
            continue;
        };
        match &command.op {
            Op::Solid {
                name,
                pos,
                angle,
                scale,
                orient,
                ..
            } => {
                let solid = out.solid(name, *pos);
                match orient {
                    Some(orient) => solid.orient(*orient),
                    None => solid.turn(*angle),
                }
                .scale(*scale)
                .tag(tag.kind, tag.id);
            }
            Op::Block {
                center,
                size,
                color,
                angle,
                orient,
                ..
            } => {
                let block = out.block(*center, *size, *color);
                match orient {
                    Some(orient) => block.orient(*orient),
                    None => block.turn(*angle),
                }
                .tag(tag.kind, tag.id);
            }
            _ => {}
        }
    }
    out.end_scene();
    out
}
