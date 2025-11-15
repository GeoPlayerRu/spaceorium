use bevy::prelude::*;

use crate::collision::{Collided, Collider, CollisionPlugin};
use crate::movable::MovablePlugin;

mod collision;
mod movable;
mod ships;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MovablePlugin)
        .add_plugins(CollisionPlugin)
        .run();
}
