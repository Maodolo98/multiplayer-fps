use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

/* fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        
        .add_startup_system()
        .add_system()
        .run();
} */

pub fn setup_fps_text(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        TextBundle::from_section(
            "FPS: ...", 
            TextStyle {
                font: asset_server.load("fonts/FiraSans-Bold.ttf"), // Assure-toi d'avoir une police
                font_size: 30.0,
                color: Color::WHITE,
            }
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..Default::default()
        }),
        FpsText,
    ));
}

#[derive(Component)]
pub struct FpsText;

pub fn update_fps_text(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut Text, With<FpsText>>,
) {
    if let Some(fps) = diagnostics.get_measurement(FrameTimeDiagnosticsPlugin::FPS) {
        if fps.value >= 50.0 {  // Seulement si FPS >= 50
            for mut text in query.iter_mut() {
                text.sections[0].value = format!("FPS: {:.1}", fps.value);
            }
        }
    }
}

