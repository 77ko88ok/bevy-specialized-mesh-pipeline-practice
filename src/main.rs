use bevy_specialized_mesh_pipeline_practice::*;

mod setup;
use setup::setup;

const SHADER_ASSET_PATH: &str = "shaders/specialized_mesh_pipeline_annotated.wesl";

fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins(CustomRenderedMeshPipelinePlugin)
    .add_systems(Startup, setup)
    .run();
}

