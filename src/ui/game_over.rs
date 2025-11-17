use bevy::{input_focus::InputFocus, prelude::*};

use crate::{GameState, score::Score};

#[derive(Component)]
pub struct Gameover;

pub fn setup_gameover(mut commands: Commands, score: Res<Score>) {
    //setup menu text
    commands.spawn((
        Text::new("U DEAD"),
        TextFont {
            font_size: 32.,
            ..default()
        },
        TextLayout::new_with_justify(Justify::Center),
        Gameover,
        Node {
            position_type: PositionType::Absolute,
            align_self: AlignSelf::Center,
            justify_self: JustifySelf::Center,
            ..default()
        },
    ));
    //Max score
    commands.spawn((
        Text::new("Your score:".to_string() + score.max_score.to_string().as_str()),
        TextLayout::new_with_justify(Justify::Center),
        Gameover,
        Node {
            position_type: PositionType::Absolute,
            align_self: AlignSelf::Center,
            justify_self: JustifySelf::Center,
            top: px(32),
            ..default()
        },
    ));
    //setup button
    commands.spawn((
        Button,
        Node {
            align_self: AlignSelf::Center,
            justify_self: JustifySelf::Center,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            top: px(64),
            ..default()
        },
        Gameover,
        children![(Text::new("Continue"))],
    ));
}

pub fn gameover_button_system(
    mut commands: Commands,
    mut input_focus: ResMut<InputFocus>,
    interaction_query: Query<(Entity, &Interaction, &mut Button), Changed<Interaction>>,
) {
    for (entity, interaction, mut button) in interaction_query {
        match interaction {
            Interaction::Pressed => {
                input_focus.set(entity);
                button.set_changed();
                commands.set_state(GameState::Game);
            }
            Interaction::Hovered => {
                input_focus.set(entity);
                button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
            }
        }
    }
}

pub fn cleanup_gameover(mut commands: Commands, query: Query<Entity, With<Gameover>>) {
    for entity in query {
        commands.get_entity(entity).unwrap().despawn();
    }
}
