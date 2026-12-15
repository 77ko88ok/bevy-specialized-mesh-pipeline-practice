use bevy_specialized_mesh_pipeline_practice::*;

mod specializedmesh;

mod setup;
use setup::setup;

fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins(CustomRenderedMeshPipelinePlugin)
    .add_systems(Startup, setup)
    .run();
}

