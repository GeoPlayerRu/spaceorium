use bevy::prelude::*;

use crate::{damagable::Damagable, score::Score, ships::player::PlayerMovement};

#[derive(Component)]
pub struct PlayerHealthDisplay;
#[derive(Component)]
pub struct PlayerScoreDisplay;

#[derive(Component)]
pub struct PlayerIntefrace;

pub fn setup_player_interface(mut commands: Commands) {
    commands.spawn((
        PlayerHealthDisplay,
        Text::new("HP: 1"),
        Node {
            left: px(5),
            top: px(5),
            ..default()
        },
        PlayerIntefrace,
    ));
    commands.spawn((
        PlayerScoreDisplay,
        Text::new("Score: 0"),
        Node {
            left: px(5),
            top: px(30),
            ..default()
        },
        PlayerIntefrace,
    ));
}

pub fn update_player_health_display(
    text_query: Single<&mut Text, With<PlayerScoreDisplay>>,
    score_query: Res<Score>,
) {
    let mut text = text_query.into_inner();
    let score = score_query.into_inner();

    text.0 = "Score:".to_string() + (score.score).to_string().as_str();
}
pub fn update_player_score_display(
    text_query: Single<&mut Text, With<PlayerHealthDisplay>>,
    player_query: Single<&Damagable, With<PlayerMovement>>,
) {
    let mut text = text_query.into_inner();
    let player = player_query.into_inner();

    text.0 = "Health:".to_string()
        + ((player.health() as f32) / (player.max_health() as f32))
            .to_string()
            .as_str();
}

pub fn cleanup_player_interface(
    mut commands: Commands,
    query: Query<Entity, With<PlayerIntefrace>>,
) {
    for entity in query {
        let Ok(mut interface) = commands.get_entity(entity) else {
            continue;
        };

        interface.despawn();
    }
}
