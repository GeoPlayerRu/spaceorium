use bevy::prelude::*;

use crate::collision::{Collided, Collider, CollisionPlugin};
use crate::damagable::DamagablePlugin;

mod collision;
mod damagable;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(DamagablePlugin)
        .add_plugins(CollisionPlugin)
        .run();
}
