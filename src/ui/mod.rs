use bevy::prelude::*;

use crate::GameState;

use game_over::*;
use main_menu::*;
use player_interface::*;

mod game_over;
mod main_menu;
mod player_interface;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InMenu), setup_menu)
            .add_systems(Update, button_system.run_if(in_state(GameState::InMenu)))
            .add_systems(OnExit(GameState::InMenu), cleanup_menu)
            .add_systems(OnEnter(GameState::Game), setup_player_interface)
            .add_systems(
                Update,
                (update_player_health_display, update_player_score_display)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(OnExit(GameState::Game), cleanup_player_interface)
            .add_systems(OnEnter(GameState::Gameover), setup_gameover)
            .add_systems(
                Update,
                gameover_button_system.run_if(in_state(GameState::Gameover)),
            )
            .add_systems(OnExit(GameState::Gameover), cleanup_gameover);
    }
}
