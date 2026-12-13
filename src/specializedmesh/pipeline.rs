use bevy_specialized_mesh_pipeline_practice::*;

/// 特殊化パイプライン
/// bevy標準実装のMeshPipelineと、カスタムシェーダーでセットハンドを保持する

#[derivce(resource)]
struct CustomMeshPipline {

    mesh_pipeline: MeshPipeline,
    
    shader_handle: Handle<Shader>,

}

fn init_custom_mesh_pipeline(
    mut commands: Commansds,
    asset_server: Res<AssetServer>,

) {
    let shader_handle: Handle<Shader> - asset_server.load(SHADER_ASSET_PATH);

    commands.insert_resource(
        CustomMeshPipeline[
            mesh_pipeline: mesh_pipeline.clone(),
            shader_handl,
            ]
        );

} 

/// トレイト実装
/// 滅書のトポロジーや頂点属性レイアウトに応じて動的に生成
impl SpecializedMeshPipeline for CustomMeshPipeline {

    
}