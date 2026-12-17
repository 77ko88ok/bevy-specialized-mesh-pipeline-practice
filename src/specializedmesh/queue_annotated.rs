use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::pipeline::CustomMeshPipeline;
use crate::specializedmesh::custom_mesh::CustomRenderedEntity;
use crate::specializedmesh::DrawSpecializedPipelineCommands;


// annotated by Nemotron 3.5 super VL
// ============================================================================
// queue_annotated.rs
// Bevy 0.20 対応。特殊化メッシュパイプラインのキューイングシステム
//
// このファイルは `src/specializedmesh/queue.rs` と同じ階層に配置します。
// 元のファイルを直接編集せず、学習・比較用の参考実装として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール (`src/specializedmesh.rs`) に
// `mod queue_annotated;` を追加し、`mod queue;` を削除（またはコメントアウト）して
// 重複定義を避けてください。また `DrawSpecializedPipelineCommands` は
// `src/specializedmesh.rs` で定義されているため、annotated 側でも
// `use crate::specializedmesh::DrawSpecializedPipelineCommands;` で参照しています。
//
// ============================================================================

/// ----------------------------------------------------------------------------
/// 概要
///
/// このモジュールは、毎フレームレンダーフェーズ（`Opaque3d`）に
/// カスタムメッシュアイテムを登録する「キューイング」処理を担います。
///
/// Bevy のレンダーパイプラインでは、大きく分けて以下の流れで描画が行われます:
///   1. Extract: メインワールド → レンダーワールドへデータをコピー
///  2. Prepare/Queue: レンダーデータを整理し、「何を描くか」をレンダーフェーズに登録
///   3. Render: 登録されたフェーズアイテムをGPUに発行
///
/// 本モジュールはステップ2（Queue）に相当し、以下を行います:
///   1. カメラごとの可視エンティティ (`CustomRenderedEntity`) を走査
///  2. 前フレームとの差分（dirty specializations）に基づき、不要なアイテムをフェーズから削除
///   3. 新規・変更のあるメッシュについて、パイプラインを特殊化し `Opaque3dBatchSetKey` /
///     `Opaque3dBinKey` とともにフェーズに追加（バッチング・MDI対応）
///
/// ----------------------------------------------------------------------------


/// ----------------------------------------------------------------------------
/// `PendingCustomMeshQueues` リソース
///
/// ビューごとの「前フレーム（prev_frame）・今回フレーム（current_frame）」の
/// キュー情報を保持するリソース。
///
/// `pub struct PendingCustomMeshQueues(pub PendingQueues);`
///
/// `PendingQueues` は `bevy_render::camera` で定義され、ビューごとに
/// 前回フレームと今回フレームのキュー状態を比較し、変更のあったエンティティ
/// のみを効率的に処理するために使われる。`Deref` / `DerefMut` により内部の
/// `PendingQueues` メソッドを直接呼び出せる。
///
/// - `prepare_for_new_frame(view_entity)` — 今回フレーム用のキュー状態をリセット・準備
/// - `prev_frame` / `current_frame` — 前回・今回のキュー参照
///
/// ----------------------------------------------------------------------------
#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomMeshQueues(pub PendingQueues);


/// ----------------------------------------------------------------------------
/// `queue_custom_mesh_pipeline` システム
///
/// `Render` スケジュールの `RenderSystems::Queue` セットで毎フレーム実行され、
/// 可視状態にある `CustomRenderedEntity` メッシュを `Opaque3d` レンダーフェーズに
/// 登録します。
///
/// システムパラメータ（Bevy 0.20 API）:
///   - `pipeline_cache: Res<PipelineCache>` — GPUパイプラインキャッシュ。
///     パイプラインの特殊化・作成に使用。
///   - `custom_mesh_pipeline: Res<CustomMeshPipeline>` — 自作パイプラインリソース。
///   - `(mut opaque_render_phases, opaque_draw_functions)`:
///     `ResMut<ViewBinnedRenderPhases<Opaque3d>>` と `Res<DrawFunctions<Opaque3d>>`。
///     ビューごとのバイン型レンダーフェーズと、そのフェーズで使う描画関数。
///   - `mut specialized_mesh_pipelines: ResMut<SpecializedMeshPipelines<CustomMeshPipeline>>`:
///     特殊化パイプラインのキャッシュ。
///   - `views: Query<(&RenderVisibleEntities, &ExtractedView)>`:
///     各ビューの可視エンティティリストと抽出済みビュー情報。
///   - `view_key_cache: Res<ViewKeyCache>`:
///     ビューごとのパイプラインキー（`MeshPipelineKey`）キャッシュ。
///   - `(render_meshes, render_mesh_instances)`:
///     `Res<RenderAssets<RenderMesh>>` と `Res<RenderMeshInstances>`。
///     レンダー用メッシュアセットとインスタンス変換情報。
///   - `mut change_tick: Local<Tick>`:
///     パイプライン変更を追跡するローカルティック（システム呼び出し間で保持）。
///   - `mesh_allocator: Res<MeshAllocator>`:
///     メッシュスラブ（GPUバッチング用の頂点/インデックスバッファ塊）を管理。
///   - `gpu_preprocessing_support: Res<GpuPreprocessingSupport>`:
///     GPUプリプロセッシング（メッシュレット化等）のサポート有無。
///   - `dirty_specializations: Res<DirtySpecializations>`:
///     前フレームから変更のあった特殊化（メッシュ／ビュー）のリスト。
///   - `mut pending_custom_mesh_queues: ResMut<PendingCustomMeshQueues>`:
///     キュー状態の管理リソース。
///   - `mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>`:
///     今回のイテレートでキューに入れたメッシュインスタンスのスクラッチ領域。
///     `MainEntityHashSet` は Bevy 0.20 で `EntityEquivalentHashSet` の別名となり
///     `EntitySet` トレイトを実装。
///
/// ----------------------------------------------------------------------------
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
    // --- 描画関数IDの取得 ------------------------------------------------
    // `opaque_draw_functions.read().id::<DrawSpecializedPipelineCommands>()`
    //   - `DrawFunctions<Opaque3d>` から、`DrawSpecializedPipelineCommands`（カスタム描画コマンド）
    //     の関数IDを取得。このIDはフェーズアイテムに紐付けられ、描画時にどの
    //     `Draw` トレイト実装を使うかを決定する。
    let draw_function = opaque_draw_functions.read().id::<DrawSpecializedPipelineCommands>();

    // --- 各ビュー（カメラ）について処理 -----------------------------------
    for (view_visible_entities, view) in views.iter() {

        // 該当ビューの Opaque3d フェーズを取得。なければスキップ。
        let Some(opaque_phase) = opaque_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        // ビューごとのパイプラインキー（view_key）をキャッシュから取得。
        let Some(&view_key) = view_key_cache.get(&view.retained_view_entity) else {
            continue;
        };

        // このビューにおいて `CustomRenderedEntity` を持つ可視エンティティリストを取得。
        // 存在しなければこのビューには描画対象がなくスキップ。
        let Some(render_visible_mesh_entities) = view_visible_entities.get::<CustomRenderedEntity>() else {
            continue;
        };

        // 今回フレーム用のキュー状態を準備。
        let view_pending_custom_mesh_queues = pending_custom_mesh_queues.prepare_for_new_frame(view.retained_view_entity);

        // --- 前フレームから変更があり、キューから除外すべきエンティティ ---
        // `dirty_specializations.iter_to_dequeue(view_entity, visible_entities)`
        //   - 変更によりパイプライン特殊化が不要になった、またはエンティティが消滅した
        //     エンティティを列挙し、フェーズから削除する。
        for &main_entity in dirty_specializations.iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities) {
            opaque_phase.remove(main_entity);
        }

        // --- 新規・変更のあるエンティティをフェーズに登録 ----------------
        // `dirty_specializations.iter_to_queue(...)`
        //   - 前フレームから変更があり、今回新しくキューに入れるべきエンティティを列挙。
        //   - `&view_pending_custom_mesh_queues.prev_frame` と比較して差分を検出。
        //   - `mesh_instances_queued_this_iteration_scratch_space` は重複登録防止用スクラッチ。
        for (render_entity, visible_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_mesh_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // レンダーメッシュインスタンスデータ（変換行列・メッシュアセットID等）を取得。
            let Some(mesh_instance) =
            render_mesh_instances.render_mesh_queue_data(*visible_entity) else {
                // メッシュインスタンスデータがない場合は今回フレームキューに記録してスキップ。
                view_pending_custom_mesh_queues.current_frame.insert((*render_entity, *visible_entity));
                continue;
            };

            // レンダーメッシュアセット（頂点バッファ・インデックスバッファ等）を取得。
            let Some(mesh) = render_meshes.get(mesh_instance.mesh_asset_id()) else {
                continue;
            };

            // GPUバッチング用のメッシュスラブを取得。
            // `mesh_allocator.mesh_slabs(mesh_asset_id)` は、同じメッシュアセットを
            // 持つインスタンスをまとめてGPUに送るためのバッファ塊情報を返す。
            let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id()) else {
                continue;
            };

            // --- メッシュパイプラインキーの合成 ---------------------------
            // `MeshPipelineKey::from_primitive_topology_and_strip_index(topology, index_format)`
            //   - メッシュのトポロジー（三角形リスト等）とインデックス形式（U16/U32等）から
    //     パイプラインキーの一部を生成。
            //   - `view_key`（ビュー由来のキー、MSAAやターゲットフォーマット等）にOR合成し、
            //     最終的な特殊化キーとする。
            let mut mesh_key = view_key;
            mesh_key |= MeshPipelineKey::from_primitive_topology_and_strip_index(
                mesh.primitive_topology(),
                mesh.index_format(),
            );

            // --- パイプラインの特殊化 ------------------------------------
            // `specialized_mesh_pipelines.specialize(&pipeline_cache, &custom_mesh_pipeline, mesh_key, &mesh.layout)`
            //   - `SpecializedMeshPipelines::specialize` は、パイプラインキーと頂点レイアウトに
    //     基づいて `RenderPipeline` を生成（またはキャッシュから取得）し、
            //     `RenderPipeline` ID（`CachedRenderPipelineId`）を返す。
            //   - 中で `CustomMeshPipeline::specialize(...)` が呼ばれ、`RenderPipelineDescriptor`
    //     が構築される。
            let pipeline_id = specialized_mesh_pipelines.specialize(
                &pipeline_cache,
                &custom_mesh_pipeline,
                mesh_key,
                &mesh.layout,
            )
            .expect("Failed to specialize mesh pipeline");

            // ティックを進めて変更を追跡。
            let next_change_tick = change_tick.get() + 1;
            change_tick.set(next_change_tick);

            // --- Opaque3d フェーズへ登録 ---------------------------------
            // `opaque_phase.add(...)` はバイン型レンダーフェーズにアイテムを追加。
            // 引数:
            //   1. Opaque3dBatchSetKey — バッチセットのキー（描画関数・パイプライン・
            //      マテリアルバインドグループインデックス・メッシュスラブ等）
            //   2. Opaque3dBinKey — ビンキングキー（メッシュアセットID等で、同じメッシュを
            //      まとめて描画するグループ単位）
            //   3. (render_entity, visible_entity) — メインエンティティとレンダーエンティティ
            //   4. current_uniform_index — モデル行列ユニフォームのインデックス
            //   5. BinnedRenderPhaseType::mesh(...) — バッチ化可否とGPUプリプロセッシング対応
            opaque_phase.add(

                Opaque3dBatchSetKey {

                    draw_function,
                    pipeline: pipeline_id,
                    material_bind_group_index: None, // ここでは専用マテリアルバインドグループを使わない
                    slabs: mesh_slabs,
                    lightmap_slab: None,

                },

                Opaque3dBinKey {

                    asset_id: mesh_instance.mesh_asset_id().into(),

                },

                (*render_entity, *visible_entity),

                mesh_instance.current_uniform_index,

                BinnedRenderPhaseType::mesh(
                    mesh_instance.should_batch(),  // 自動GPUバッチ化可能か
                    &gpu_preprocessing_support,    // GPUプリプロセッシングサポート
                ),

            );

        }

    }

}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `PendingQueues` (bevy_render::camera): ビューごとの前フレーム/今回フレーム
//   キュー情報。`prepare_for_new_frame(view_entity)` で今回用をリセット。
//   `PendingCustomMeshQueues(pub PendingQueues)` は `Deref`/`DerefMut` でラップ。
// - `ViewBinnedRenderPhases<Opaque3d>` (bevy_render::render_phase):
//   `HashMap<RetainedViewEntity, BinnedRenderPhase<Opaque3d>>` を内部に持つ。
//   ビューごとに「バイン（Bin）」単位で整理されたレンダーフェーズ。
//   `get_mut(view_entity)`, `add(...)`, `remove(entity)` を持つ。
// - `DrawFunctions<Opaque3d>` (bevy_render::render_phase):
//   フェーズに登録可能な描画関数のコレクション。`.id::<T>()` でID取得。
// - `SpecializedMeshPipelines<P>` (bevy_render::render_resource):
//   特殊化パイプラインのキャッシュ。`specialize(&cache, &pipeline, key, layout)` でID取得。
// - `RenderVisibleEntities` (bevy_render::view): ビューから見えるエンティティの
//   コンポーネント別リスト。`.get::<T>()` で特定コンポーネント保持者を取得。
// - `ExtractedView` (bevy_render::view): 抽出済みビュー情報。`retained_view_entity`
//   (`RetainedViewEntity`) を持つ。
// - `ViewKeyCache` (bevy_render::pbr): ビューごとの `MeshPipelineKey` キャッシュ。
// - `RenderAssets<RenderMesh>` (bevy_render::render_asset):
//   レンダーワールド用メッシュアセットの管理リソース。`.get(asset_id)` で取得。
// - `RenderMeshInstances` (bevy_render::pbr): メッシュインスタンス（変換・
//   ユニフォームインデックス等）の管理。`.render_mesh_queue_data(entity)` で取得。
// - `MeshAllocator` (bevy_render::mesh::allocator): メッシュスラブ（GPUバッチング
//   用バッファ塊）を管理。`.mesh_slabs(asset_id)` でスラブ取得。
// - `GpuPreprocessingSupport` (bevy_render::batching::gpu_preprocessing):
//   GPUプリプロセッシング（メッシュレット化等）のサポート有無。
// - `DirtySpecializations` (bevy_render::camera): 前フレームから変更のあった
//   特殊化情報。`iter_to_dequeue` / `iter_to_queue` で差分エンティティを列挙。
// - `MainEntityHashSet` (bevy_render::sync_world): Bevy 0.20 では
//   `EntityEquivalentHashSet` の別名で、`EntitySet` トレイトを実装。
// - `Opaque3dBatchSetKey` / `Opaque3dBinKey` (bevy_core_pipeline::core_3d):
//   バッチセットキーとビンキングキー。`Opaque3d` フェーズへの登録に使用。
//   `draw_function`, `pipeline`, `slabs`, `asset_id` 等を含む。
// - `BinnedRenderPhaseType::mesh(should_batch, &gpu_preprocessing_support)`:
//   メッシュ用バイン相の種別。自動バッチ化可否とGPUプリプロセッシング対応を指定。
// - `PipelineCache` (bevy_render::render_resource): GPUパイプラインキャッシュ。
//   `specialize` の結果をキャッシュし、重複パイプライン生成を避ける。
//
// Bevy 0.20 変更点に関する補足:
// - Render スケジュール内のシステムセット順序が `chain_weak` に緩和され、
//   データアクセスが競合しない限り隣接セット間で並列実行されうる。
//   `Commands` 等の同期ポイントや排他システムは従来通り順序が保証される。
// - `MainEntityHashSet`/`MainEntityHashMap` は `EntityEquivalentHashSet`/`EntityEquivalentHashMap`
//   の別名となり、`EntitySet` トレイトを実装。
// - WESL がシェーダー標準言語（本モジュールでは間接的に `pipeline.rs` 経由で関連）。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/specializedmesh.rs` のモジュール宣言を差し替え:
//
//    mod queue_annotated;   // 追加
//    // mod queue;           // 削除またはコメントアウト
//
// 2. `use queue::{...}` は `use queue_annotated::{...}` に差し替えます。
//
// 3. 元の `queue.rs` はディスク上に残しておき、参照用として比較に使ってください.
//
// ============================================================================
