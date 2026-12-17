use bevy_specialized_mesh_pipeline_practice::*;

#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};


fn main() {
    let mut app = App::new();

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

// setup 

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {

    // position, colorをもつカスタムメッシュ
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(
        Indices::U32(vec![0,1,2])
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            vec3(-0.5, -0.5, 0.0),
            vec3(0.5, -0.5, 0.0),
            vec3(0.0, 0.25, 0.0),
        ],
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![
            vec4(1.0, 0.0, 0.0, 1.0),
            vec4(0.0, 1.0, 0.0, 1.0),
            vec4(0.0, 0.0, 1.0, 1.0),
        ],
    );

    // バッチ処理の確認のため３つの三角形を異なる位置に生成
    for (x, y) in [-0.5, 0.0, 0.5].into_iter().zip([-0.25, 0.5, -0.25]) {
        commands.spawn(
            (
                CustomRenderedEntity,
                Mesh3d(meshes.add(mesh.clone())),
                Transform::from_xyz(x, y, 0.0),
            )
        );
    }

    commands.spawn(
        (
            CustomRenderedEntity,
            Mesh3d(
                meshes.add(
                    Rectangle::new(0.5, 0.5)
                    .mesh()
                    .build()
                    .with_removed_attribute(Mesh::ATTRIBUTE_NORMAL)
                    .with_removed_attribute(Mesh::ATTRIBUTE_UV_0)
                    .compressed_mesh(&MeshCompressionArgs::regular())
                    .unwrap(),
                ),
            ),
            Transform::from_xyz(0.0, -1.0 / 3.0, -1.0),
        )
    );

    // カメラ
    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.0,3.0).looking_at(Vec3::ZERO, Vec3::Y),
        )
    );

}

// specializedmesh

pub const SHADER_ASSET_PATH: &str = "shaders/specialized_mesh_pipeline.wesl";


// 描画コマンドのタプル
//pub type DrawSpecializedPipelineCommands = (
//    SetItemPipeline, // 特殊化パイプライン
//    SetMeshViewBindGroup<0>, // Group 0: カメラ・ビュー行列
//    SetMeshViewEmptyBindGroup<1>, // Group 1:空のマテリアル
//   SetMeshBindGroup<2>, // メッシュtranfromのユニフォーム
//    DrawMesh, // VBO/IBOバインドとpass.draw_indexedを発行
//);

// custom_mesh

// #[derive(Clone, Component, ExtractComponent)]
// #[require(VisibilityClass)]
// #[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
// #[extract_app(RenderApp)]
// pub struct CustomRenderedEntity;


/// プラグイン構造体
/// render_appにresource, render_command, queueを登録する

pub struct CustomRenderedMeshPipelinePlugin;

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
        .init_resource::<SpecializedMeshPipelines<CustomMeshPipeline>>()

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
                RenderSystems::Queue
            ),
        );

    }

}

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


// queue
#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomMeshQueues(pub PendingQueues);

// 可視状態にある CustomRenderedEntityのメッシュを抽出
// トポロジーに応じたパイプラインを特殊化
// Opaque3dフェーズにバッチ可能なメッシュアイテムをqueueに登録する

pub fn queue_custom_mesh_pipeline(

    pipeline_cache: Res<PipelineCache>,
    
    custom_mesh_pipeline: Res<CustomMeshPipeline>,
    
    (
        mut opaque_render_phases, 
        opaque_draw_functions
    ): (
        ResMut<ViewBinnedRenderPhases<Opaque3d>>,
        Res<DrawFunctions<Opaque3d>>,
    ),

    mut specialized_mesh_pipelines: ResMut<SpecializedMeshPipelines<CustomMeshPipeline>>,

    views: Query<(&RenderVisibleEntities, &ExtractedView)>,

    view_key_cache: Res<ViewKeyCache>,

    (
        render_meshes,
        render_mesh_instances
    ): (
        Res<RenderAssets<RenderMesh>>,
        Res<RenderMeshInstances>,
    ),

    mut change_tick: Local<Tick>,

    mesh_allocator: Res<MeshAllocator>,

    gpu_preprocessing_support: Res<GpuPreprocessingSupport>,

    dirty_specializations: Res<DirtySpecializations>,

    mut pending_custom_mesh_queues: ResMut<PendingCustomMeshQueues>,

    mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>,

) {
    let draw_function = opaque_draw_functions.read().id::<DrawSpecializedPipelineCommands>();

    for (view_visible_entities, view) in views.iter() {

        let Some(opaque_phase) = opaque_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        let Some(&view_key) = view_key_cache.get(&view.retained_view_entity) else {
            continue;
        };

        let Some(render_visible_mesh_entities) = view_visible_entities.get::<CustomRenderedEntity>() else {
            continue;
        };

        let view_pending_custom_mesh_queues = pending_custom_mesh_queues.prepare_for_new_frame(view.retained_view_entity);

        for &main_entity in dirty_specializations.iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities) {
            opaque_phase.remove(main_entity);
        }

        for (render_entity, visible_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_mesh_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            let Some(mesh_instance) = 
            render_mesh_instances.render_mesh_queue_data(*visible_entity) else {
                view_pending_custom_mesh_queues.current_frame.insert((*render_entity, *visible_entity));
                continue;
            };

            let Some(mesh) = render_meshes.get(mesh_instance.mesh_asset_id()) else {
                continue;
            };

            let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id()) else {
                continue;
            };

            // メッシュのトポロジー情報に基づいてキーを合成する
            let mut mesh_key = view_key;
            mesh_key |= MeshPipelineKey::from_primitive_topology_and_strip_index(
                mesh.primitive_topology(),
                mesh.index_format(),
            );

            // パイクラインの特殊化
            let pipeline_id = specialized_mesh_pipelines.specialize(
                &pipeline_cache,
                &custom_mesh_pipeline,
                mesh_key,
                &mesh.layout,
            )
            .expect("Failed to specialize mesh pipeline");

            let next_change_tick = change_tick.get() + 1;
            change_tick.set(next_change_tick);

            // Opaque3dフェーズにメッシュ情報を登録
            // 自動GPUバッチ化・MDI有効化
            opaque_phase.add(

                Opaque3dBatchSetKey {

                    draw_function,
                    pipeline: pipeline_id,
                    material_bind_group_index: None,
                    slabs: mesh_slabs,
                    lightmap_slab: None,

                },

                Opaque3dBinKey {

                    asset_id: mesh_instance.mesh_asset_id().into(),

                },

                (*render_entity, *visible_entity), 
                
                mesh_instance.current_uniform_index,
                
                BinnedRenderPhaseType::mesh(
                    mesh_instance.should_batch(),
                    &gpu_preprocessing_support,
                ),

            );

        }

    }

}


// pipeline

// This contains the state needed to specialize a mesh pipeline
#[derive(Resource)]
pub struct CustomMeshPipeline {
    /// The base mesh pipeline defined by bevy
    ///
    /// This isn't required, but if you want to use a bevy `Mesh` it's easier when you
    /// have access to the base `MeshPipeline` that bevy already defines
    pub mesh_pipeline: MeshPipeline,
    /// Stores the shader used for this pipeline directly on the pipeline.
    /// This isn't required, it's only done like this for simplicity.
    pub shader_handle: Handle<Shader>,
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