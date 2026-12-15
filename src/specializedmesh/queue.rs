use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::pipeline::CustomMeshPipeline;
use crate::specializedmesh::custom_mesh::CustomRenderedEntity;
use crate::specializedmesh::DrawSpecializedPipelineCommands;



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
        Res<RenderMeshInstances>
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