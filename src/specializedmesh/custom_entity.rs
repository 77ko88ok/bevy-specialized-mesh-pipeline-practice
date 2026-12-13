use bevy_specialized_mesh_pipeline_practice::*;

#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = bisibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
struct CustomRenderedEntity;


// 描画コマンドのタプル
type DrawSpecializedPipelineCommands = {
    SetItemPipeline, // 特殊化パイプライン
    SetMeshViewBindGroup<0>, // Group 0: カメラ・ビュー行列
    SetMeshViewEmptyBindGroup<1>, // Group 1:空のマテリアル
    SetMeshBindGroup<2>, // メッシュtranfromのユニフォーム
    DrawMesh, // VBO/IBOバインドとpass.draw_indexedを発行
};

