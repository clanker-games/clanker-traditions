//! The game: its assets folder is its asset list, the log looks as it is, and
//! every frame can be drawn by the GPU.

use std::path::Path;

use engine::assets::{Assets, check_folder};
use engine::parts::check_gpu;
use engine::prelude::*;
use traditions::logrolling::{LOG_LENGTH, LOG_RADIUS};
use traditions::{SEATS, Tuning, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

/// The log is drawn by the numbers the physics turn it by.
#[test]
fn the_log_s_mesh_is_its_body() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let log = assets.mesh("log").expect("a mesh named log");
    let (mut wide, mut long) = (0.0f32, 0.0f32);
    for corner in log.corners() {
        wide = wide.max(vec2(corner.x, corner.y).length());
        long = long.max(corner.height.abs() * 2.0);
    }
    assert!((wide - LOG_RADIUS).abs() < 0.05, "{wide}");
    assert_eq!(long, LOG_LENGTH);
}

/// Every player on the log is drawn, and the person's own has the ring.
#[test]
fn everyone_is_in_view_when_a_fall_begins() {
    let world = World::new(1, Tuning::default());
    let camera = world.camera();
    for roller in &world.round.rollers {
        let at = camera
            .project(roller.pos, World::CANVAS_SIZE)
            .expect("in front of the camera");
        assert!(
            (40.0..600.0).contains(&at.x) && (60.0..300.0).contains(&at.y),
            "{at:?}"
        );
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    let tagged = |kind| {
        list.commands()
            .iter()
            .filter(|command| command.tag.is_some_and(|tag| tag.kind == kind))
            .count()
    };
    assert_eq!(tagged("ring"), 1);
    assert!(tagged("roller") >= 8 * SEATS);
}

/// A game in 3D is drawn by the GPU in its window: the drum, the log, going in,
/// the end of the fall and the next one.
#[test]
fn every_frame_with_a_scene_is_drawn_on_the_gpu() {
    let script = Script::parse_inline("wait:120 right:240 wait:120 a:10 wait:100 up:300 wait:60")
        .expect("a valid script");
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    for frame in (0..=run.end()).step_by(3) {
        runner.run_to(frame);
        let mut list = DrawList::new();
        runner.state().draw(&mut list);
        if let Err(why) = check_gpu::<World>(&list) {
            panic!("frame {frame}: {why}");
        }
    }
}
