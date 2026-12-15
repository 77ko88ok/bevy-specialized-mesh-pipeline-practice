use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::CustomRenderedEntity;
use crate::specializedmesh::pipeline::{
    CustomMeshPipeline,
};

/// プラグイン構造体
/// render_appにresource, render_command, queueを登録する

struct CustomRenderedMeshPipelinePlugin;

impl Plugin for CustomRenderedMeshPipelinePlugin {

    fn build(&self, app: &mut App) {

        app.add_plugins(
            ExtractComponentPlugin::<CustomRenderedEntity>::default()
        );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        // キャッシュ
        .init_resource::<SpecializedMeshPipeline<CustomMeshPipeline>>()

        .init_resource::<PendingCustomMeshQueues>()

        .add_render_command::<Opaque3d, DrawSpecializedPipelineCommands>()

        // Opaque3d用描画コマンド
        .add_systems(
            RenderStartup,
            init_custom_mesh_pipeline.after(MeshPipelineSystems)
        )


        .add_systems(
            Render,
            queue_custom_mesh_pipeline.in_set(
                RenderSystems::Queues
            ),
        );

    }

}