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
/// meshのトポロジーや頂点属性レイアウトに応じて動的に生成
impl SpecializedMeshPipeline for CustomMeshPipeline {
    
    type Key = MeshPipelineKey;

    // メッシュのレイアウト情報に基づいてパイプライン定義をカスタマイズする
    fn specialize(

        &self,
        mesh_key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,

    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {

        let mut shader_defs = Vec::new();

        let mut vertex_attributes = Vec::new();

        // 位置属性 ATTRIBUTE_POSITION　の検証とアライメント設定
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {

            if layout.0.get_attribute_compression().contains(MeshAttributeCompressionFlags::COMPRESS_POSITION) {

                shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());

            }

            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));

        }

        // 属性配列から自動的にVertexBufferLayoutを抽出する
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;

        let view_layout = self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey)::from(mesh_key);

        Ok(RenderPipelineDescriptor {

            label: Some("Specialized Mesh Pipeline".into()),

            layout: vec![
                view_layout.main_layout, // bind group 0 : View
                view_layout.empty_layout, // bind group 1 : Material (Empty)
                self.mesh_pipeline.mesh_layouts.model_only.clone(), // bind group 2 : Model Transform
            ],

            vertex: VertexState {
                shader: self.shader_handle.clone(),
                shader_defs: shader_defs.clone(),
                buffers: vec![vertex_buffer_layout], //動的抽出したレイアウト
                ..default()
            },

            fragment: Some(FragmentState {
                shader: self.shader_handle.clone(),
                shader_defs,
                targets: vec![Some(ColorTargetState {
                    format: mesh_key.target_format(),
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }
            ),

            primitive: PrimitiveState {
                topology: mesh_key.primitive_topology(),
                strip_index_format: mesh_key.strip_index_format(),

                // つづき
            }


        }
        
        )


    }

    
}