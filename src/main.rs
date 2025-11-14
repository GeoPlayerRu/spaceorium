use bevy::prelude::*;

use crate::damagable::DamagablePlugin;

mod damagable;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(DamagablePlugin)
        .run();
}
