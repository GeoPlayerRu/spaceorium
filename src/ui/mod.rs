use bevy::prelude::*;

use crate::GameState;

use game_over::*;
use main_menu::*;

mod game_over;
mod main_menu;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InMenu), setup_menu)
            .add_systems(Update, button_system.run_if(in_state(GameState::InMenu)))
            .add_systems(OnExit(GameState::InMenu), cleanup_menu);
    }
}
