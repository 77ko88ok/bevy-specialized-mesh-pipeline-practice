use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::pipeline::{
    CustomMeshPipeline,
};
use crate::specializedmesh::queue::{
    PendingCustomMeshQueues,
    queue_custom_mesh_pipeline,
};
use crate::specializedmesh::DrawSpecializedPipelineCommands;
use crate::specializedmesh::pipeline::init_custom_mesh_pipeline;


// annotated by Nemotron 3.5 super VL
// ============================================================================
// custom_mesh_annotated.rs
// Bevy 0.20 対応。specialized mesh パイプラインの登録エントリーポイント
//
// このファイルは `src/specializedmesh/custom_mesh.rs` と同じ階層に配置します。
// 元のファイルを直接編集せず、学習・比較用の参考実装として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール (`src/specializedmesh.rs`) に
// `mod custom_mesh_annotated;` を追加し、`mod custom_mesh;` を削除（またはコメントアウト）して
// 重複定義を避けてください。また、`DrawSpecializedPipelineCommands` や
// `SHADER_ASSET_PATH` は `src/specializedmesh.rs` で定義されているため、
// annotated 側でも同等の定義が必要になります（ここでは元ファイルから `use` しています）。
//
// ============================================================================

/// ----------------------------------------------------------------------------
/// 概要
///
/// このモジュールは、カスタムメッシュを Bevy のレンダーパイプラインに
/// 組み込むためのエントリーポイントです。
///
/// 主な役割:
///   1. `CustomRenderedEntity` コンポーネントの定義（メインワールド → レンダーワールドへ抽出）
///   2. `CustomRenderedMeshPipelinePlugin` によるレンダーアプリへのリソース・システム・描画コマンド登録
///
/// Bevy のレンダーアーキテクチャでは、メインワールド（ゲームロジック）と
/// レンダーワールド（GPU描画）は分離されており、毎フレーム `ExtractSchedule`
/// によりメインワールドの変更がレンダーワールドへコピーされます。
/// このモジュールは、その橋渡しとレンダー側の初期設定を担います。
/// ----------------------------------------------------------------------------

/// ----------------------------------------------------------------------------
/// `CustomRenderedEntity` コンポーネント
///
/// カスタムメッシュパイプラインで描画対象となるエンティティに付与するマーカーコンポーネント。
/// このコンポーネントを持つエンティティのみが、レンダーワールドに抽出され、
/// `Opaque3d` フェーズに登録されます。
///
/// Bevy 0.20 における抽出（Extraction）の変更点:
///   抽出はもはやメインワールド/レンダーワールドに限定されず、任意のワールド間で行えます。
///   したがって `ExtractComponent` をderiveする際、`#[extract_app(RenderApp)]` で
///   抽出先のサブアプリを明示する必要があります。
/// ----------------------------------------------------------------------------
#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
pub struct CustomRenderedEntity;

/// `#[derive(Clone, Component, ExtractComponent)]`
///   - `Component`: ECS のコンポーネントとして登録。Bevy のクエリやシステムパラメータで扱えるようにする。
///   - `ExtractComponent`: `ExtractSchedule` 実行時にメインワールドからレンダーワールドへ自動コピーされる。
///     `ExtractComponent` トレイトは `bevy_render::extract_component` に定義され、
///     内部的に `SyncToRenderWorld` マーカーを付与したエンティティをレンダーワールドへ複製する。
///   - `Clone`: 抽出時にワールド間で値を複製するために必要。
///
/// `#[require(VisibilityClass)]`
///   - エンティティに `CustomRenderedEntity` が追加されたとき、`VisibilityClass` も自動的に追加される。
///   - `VisibilityClass` は `bevy::core_pipeline::core_3d::Opaque3d` などのレンダーフェーズと
///     可視性判定で使われる。Bevy 0.20 では可視性システムとの連携に必須。
///
/// `#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]`
///   - コンポーネント追加時のコールバック。`add_visibility_class` は該当エンティティに
///     適切な可視性クラスを設定し、カメラによる可視性判定（`RenderVisibleEntities`）に参加させる。
///
/// `#[extract_app(RenderApp)]`
///   - Bevy 0.20 の変更点。抽出先を `RenderApp` サブアプリに明示。
///   - 0.19 までは暗黙的にレンダーワールドへ抽出されたが、0.20 では `extract_app` で指定必須。
///     複数のサブアプリへ抽出する場合は `#[extract_app(RenderApp, AudioApp)]` と列挙可能。


/// ----------------------------------------------------------------------------
/// `CustomRenderedMeshPipelinePlugin` プラグイン構造体
///
/// `App` および `RenderApp` に対し、カスタムメッシュパイプラインに必要な
/// リソース、レンダーコマンド、システムを登録する。
///
/// プラグインは `build(&self, app: &mut App)` を実装し、
/// `add_plugins` でアプリケーションに組み込まれる。
/// ----------------------------------------------------------------------------
pub struct CustomRenderedMeshPipelinePlugin;

impl Plugin for CustomRenderedMeshPipelinePlugin {

    fn build(&self, app: &mut App) {

        // --- メインワールド側の登録 ---------------------------------------

        // `ExtractComponentPlugin::<CustomRenderedEntity>::default()`
        //   - `ExtractComponent` をderiveしたコンポーネントを、ExtractSchedule で
        //     メインワールド → レンダーワールドへ抽出する仕組みを有効化する。
        //   - 内部的に `SyncToRenderWorld` を処理するシステムを登録する。
        app.add_plugins(
            ExtractComponentPlugin::<CustomRenderedEntity>::default()
        );

        // --- レンダーワールド（RenderApp）側の登録 ------------------------

        // `app.get_sub_app_mut(RenderApp)`
        //   - Bevy はメインアプリとは別に `RenderApp` というサブアプリを持ち、
        //     ここでレンダー専用のリソース・システムを管理する。
        //   - `get_sub_app_mut` で可変参照を取得し、レンダーアプリにリソースやシステムを追加する。
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        // キャッシュリソースの初期化
        .init_resource::<SpecializedMeshPipelines<CustomMeshPipeline>>()

        // 並列キュー管理リソースの初期化
        .init_resource::<PendingCustomMeshQueues>()

        // 描画コマンドを Opaque3d フェーズに登録
        .add_render_command::<Opaque3d, DrawSpecializedPipelineCommands>()

        // --- RenderStartup システム ---------------------------------------

        // `.add_systems(RenderStartup, init_custom_mesh_pipeline.after(MeshPipelineSystems))`
        //   - `RenderStartup`: レンダーアプリの初期化時に一度だけ実行されるスケジュール。
        //   - `init_custom_mesh_pipeline`: `CustomMeshPipeline` リソースを生成し挿入する。
        //   - `.after(MeshPipelineSystems)`: Bevy 標準の `MeshPipeline` が初期化された後に
        //     実行されるよう順序を指定（`MeshPipeline` への依存を解決）。
        //   - Bevy 0.20 ではレンダースケジュールのセット間順序が `chain_weak` に緩和されたが、
        //     明示的な依存関係（`after`）は依然として有効。
        .add_systems(
            RenderStartup,
            init_custom_mesh_pipeline.after(MeshPipelineSystems)
        )


        // --- Render システム（毎フレーム）---------------------------------

        // `.add_systems(Render, queue_custom_mesh_pipeline.in_set(RenderSystems::Queue))`
        //   - `Render`: レンダーワールドの毎フレーム実行スケジュール。
        //   - `queue_custom_mesh_pipeline`: 可視エンティティを走査し、Opaque3d フェーズに
        //     メッシュアイテムを登録するキューイングシステム。
        //   - `.in_set(RenderSystems::Queue)`: `RenderSystems::Queue` セットに所属。
        //     このセットは「何を描画するか（フェーズアイテムの登録）」を決定する段階。
        //   - Bevy 0.20 では Render スケジュール内のセット順序が弱順序化されたため、
        //     データアクセスが競合しない限り隣接セット間で並列実行されうる。
        //     ただし `Commands` 等の同期ポイントや排他システムは従来通り順序が保証される。
        .add_systems(
            Render,
            queue_custom_mesh_pipeline.in_set(
                RenderSystems::Queue
            ),
        );

    }

}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `Plugin` (bevy_ecs::plugin): アプリケーションへの拡張登録インターフェイス。
//   `build(&self, app: &mut App)` を実装する。
// - `ExtractComponent` (bevy_render::extract_component::ExtractComponent):
//   メインワールドのコンポーネントをレンダーワールドへ自動抽出するderiveマクロ。
//   0.20 では `#[extract_app(TargetApp)]` で抽出先を指定必須。
// - `ExtractComponentPlugin<T>` (bevy_render::extract_component):
//   `ExtractComponent` をderiveした型 T の抽出処理を有効化するプラグイン。
// - `RenderApp` (bevy_render::render_app): レンダー専用のサブアプリ。
//   レンダーリソース・システムはここに登録する。
// - `SpecializedMeshPipelines<P>` (bevy_render::render_resource):
//   メッシュパイプラインの特殊化結果をキャッシュするリソース。
//   パイプラインキー（MeshPipelineKeyなど）ごとに RenderPipeline を生成・再利用。
// - `PendingQueues` (bevy_render::camera):
//   ビューごとの「前フレーム・今回フレーム」のキュー情報を管理する構造体。
//   ここでは `PendingCustomMeshQueues(pub PendingQueues)` でラップ。
// - `add_render_command::<Phase, DrawCommand>()` (bevy_render::render_phase):
//   指定フェーズ（Opaque3dなど）にカスタム描画コマンドを登録。
//   実際のGPU描画命令は `Draw` トレイト実装に委ねられる。
// - `RenderStartup` / `Render` (bevy_render):
//   レンダーアプリのスケジュール。前者は初期化1回、後者は毎フレーム。
// - `RenderSystems::Queue` (bevy_render):
//   フェーズアイテムをレンダーフェーズに登録するシステムセット。
// - `DrawSpecializedPipelineCommands`:
//   `src/specializedmesh.rs` で定義された描画コマンドのタプル。
//   (SetItemPipeline, SetMeshViewBindGroup<0>, SetMeshViewEmptyBindGroup<1>,
//    SetMeshBindGroup<2>, DrawMesh) の組み合わせ。
// - `VisibilityClass`, `visibility::add_visibility_class::<T>()`:
//   可視性クラス。エンティティがどのカメラから見えるかを判定する際に使用。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/specializedmesh.rs` のモジュール宣言を差し替え:
//
//    mod custom_mesh_annotated;   // 追加
//    // mod custom_mesh;           // 削除またはコメントアウト
//
// 2. `use custom_mesh::{...}` は `use custom_mesh_annotated::{...}` に差し替えます。
//
// 3. 元の `custom_mesh.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
