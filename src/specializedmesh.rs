use bevy_specialized_mesh_pipeline_practice::*;

pub mod custom_mesh;
pub mod pipeline;
pub mod queue;

pub const SHADER_ASSET_PATH: &str = "shaders/specialized_mesh_pipeline_annotated.wesl";

#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
pub struct CustomRenderedEntity;


// 描画コマンドのタプル
pub type DrawSpecializedPipelineCommands = (
    SetItemPipeline, // 特殊化パイプライン
    SetMeshViewBindGroup<0>, // Group 0: カメラ・ビュー行列
    SetMeshViewEmptyBindGroup<1>, // Group 1:空のマテリアル
    SetMeshBindGroup<2>, // メッシュtranfromのユニフォーム
    DrawMesh, // VBO/IBOバインドとpass.draw_indexedを発行
);

