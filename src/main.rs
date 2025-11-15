use bevy::prelude::*;

use crate::collision::CollisionPlugin;
use crate::damagable::DamagablePlugin;
use crate::projectile::ProjectilePlugin;
use crate::ships::ShipsPlugin;
use crate::velocity::VelocityPlugin;

mod collision;
mod damagable;
mod projectile;
mod ships;
mod velocity;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(VelocityPlugin)
        .add_plugins(CollisionPlugin)
        .add_plugins(ShipsPlugin)
        .add_plugins(DamagablePlugin)
        .add_plugins(ProjectilePlugin)
        .run();
}
