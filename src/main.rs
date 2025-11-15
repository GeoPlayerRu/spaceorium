use bevy::prelude::*;

use crate::collision::{Collided, Collider, CollisionPlugin};
use crate::movable::DamagablePlugin;

mod collision;
mod movable;
mod ships;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(DamagablePlugin)
        .add_plugins(CollisionPlugin)
        .run();
}
