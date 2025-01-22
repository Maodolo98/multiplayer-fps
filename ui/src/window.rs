use bevy::prelude::*;

// Fonction pour lancer le jeu avec Bevy
pub fn launch_game() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup) // Utilisation de `add_systems` avec le label `Startup`
        .run();
}

pub fn setup(mut commands: Commands) {
    // Ajout de la caméra
    commands.spawn(Camera2dBundle::default());

    // Ajout d'un sprite simple
    commands.spawn(SpriteBundle {
        sprite: Sprite {
            color: Color::rgb(0.5, 0.5, 1.0),
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..Default::default()
        },
        ..Default::default()
    });
}
