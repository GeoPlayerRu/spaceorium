use bevy::prelude::*;
use std::default::Default;

use crate::GameState;

pub struct DamagablePlugin;

impl Plugin for DamagablePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            broken_ships_cleanup.run_if(in_state(GameState::Game)),
        );
    }
}

#[derive(Component)]
pub struct Damagable {
    hp: u32,
    max_hp: u32,
}

impl Default for Damagable {
    fn default() -> Self {
        Self { max_hp: 15, hp: 15 }
    }
}

impl Damagable {
    pub fn new(max_hp: u32) -> Damagable {
        Damagable { max_hp, hp: max_hp }
    }

    pub fn damage(&mut self, amount: u32) {
        if amount > self.hp {
            self.hp = 0;
            return;
        }
        self.hp -= amount;
    }
}

pub fn broken_ships_cleanup(mut commands: Commands, query: Query<(Entity, &Damagable)>) {
    for (entity, damagable) in query {
        if damagable.hp == 0 {
            commands.get_entity(entity).unwrap().despawn();
        }
    }
}
