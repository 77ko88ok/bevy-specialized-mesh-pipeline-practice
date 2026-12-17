use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::SHADER_ASSET_PATH;

/// 特殊化パイプライン
/// bevy標準実装のMeshPipelineと、カスタムシェーダーでセットハンドを保持する

#[derive(Resource)]
pub struct CustomMeshPipeline {

    mesh_pipeline: MeshPipeline,
    
    shader_handle: Handle<Shader>,

}

pub fn init_custom_mesh_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mesh_pipeline: Res<MeshPipeline>,

) {
    let shader_handle: Handle<Shader> = asset_server.load(SHADER_ASSET_PATH);

    commands.insert_resource(
        CustomMeshPipeline {
            mesh_pipeline: mesh_pipeline.clone(),
            shader_handle,
        }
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

        // カラー属性を持っているものを検出し、シェーダー定義を有効にする
        // !! ここを書き損じて、三角形のカラーが表示されなかった !!
        // とても良い教訓だった
        if layout.0.contains(Mesh::ATTRIBUTE_COLOR) {
            shader_defs.push("VERTEX_COLORS".into());
            // シェーダーのロケーションと合致させる
            vertex_attributes.push(Mesh::ATTRIBUTE_COLOR.at_shader_location(1));
        }
        

        // 属性配列から自動的にVertexBufferLayoutを抽出する
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;

        let view_layout = self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey::from(mesh_key));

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
                front_face: FrontFace::Ccw,
                cull_mode: Some(Face::Back),
                polygon_mode: PolygonMode::Fill,
                ..default()
            },

            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::GreaterEqual),
                stencil: default(),
                bias: default(),
            }),

            multisample: MultisampleState {
                count: mesh_key.msaa_samples(),
                ..default()
            },
            ..default()

        }
        )
    }
}