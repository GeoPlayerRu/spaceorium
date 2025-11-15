use bevy::prelude::*;

pub mod enemy;
pub mod player;

pub struct ShipsPlugin;

impl Plugin for ShipsPlugin {
    fn build(&self, app: &mut bevy::app::App) {}
}
