use bevy::prelude::*;

use crate::collision::CollisionPlugin;
use crate::damagable::DamagablePlugin;
use crate::movable::MovablePlugin;
use crate::ships::ShipsPlugin;

mod collision;
mod damagable;
mod movable;
mod projectile;
mod ships;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MovablePlugin)
        .add_plugins(CollisionPlugin)
        .add_plugins(ShipsPlugin)
        .add_plugins(DamagablePlugin)
        .run();
}
