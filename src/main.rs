use bevy_specialized_mesh_pipeline_practice::*;

mod specializedmesh;
use specializedmesh::custom_mesh::CustomRenderedMeshPipelinePlugin;

mod setup;
use setup::setup;

// debug用
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};


fn main() {
    let mut app = App::new();

    // debug用
    #[cfg(feature = "debug")]
    app
    .add_plugins(
        DefaultPlugins.set(
            LogPlugin {
                filter: "wgpu=info, bevy_render=info, bevy_ecs=info".to_string(),
                ..Default::default()
            }
        ),
    )
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    #[cfg(not(feature = "debug"))]
    app.add_plugins(DefaultPlugins);

    app
    .add_plugins(CustomRenderedMeshPipelinePlugin)
    .add_systems(Startup, setup)
    .run();
}

