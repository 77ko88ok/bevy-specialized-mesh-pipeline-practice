use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::SHADER_ASSET_PATH;


// annotated by Nemotron 3.5 super VL
// ============================================================================
// pipeline_annotated.rs
// Bevy 0.20 対応。カスタム特殊化メッシュパイプラインの定義
//
// このファイルは `src/specializedmesh/pipeline.rs` と同じ階層に配置します。
// 元のファイルを直接編集せず、学習・比較用の参考実装として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール (`src/specializedmesh.rs`) に
// `mod pipeline_annotated;` を追加し、`mod pipeline;` を削除（またはコメントアウト）して
// 重複定義を避けてください。また `SHADER_ASSET_PATH` は `src/specializedmesh.rs`
// で定義されているため、annotated 側でも `use crate::specializedmesh::SHADER_ASSET_PATH;`
// で参照しています。
//
// ============================================================================

/// ----------------------------------------------------------------------------
/// 概要
///
/// このモジュールは、カスタムシェーダーを用いた「特殊化メッシュパイプライン」
/// (`SpecializedMeshPipeline`) を実装します。
///
/// Bevy の `SpecializedMeshPipeline` トレイトは、メッシュのトポロジーや頂点属性
/// レイアウトに応じて、実行時に `RenderPipelineDescriptor`（レンダーパイプライン記述子）
/// を動的に生成する仕組みです。たとえば「頂点カラーあり/なし」や「圧縮位置属性
/// あり/なし」などのバリエーションを、シェーダ定義（shader_defs）を切り替えることで
/// 1つのシェーダーAssetから複数のパイプラインを派生できます。
///
/// 本モジュールの役割:
///   1. `CustomMeshPipeline` リソース（`MeshPipeline` とシェーダーハンドルを保持）
///   2. `init_custom_mesh_pipeline` システム（レンダー起動時にリソースを初期化）
///   3. `SpecializedMeshPipeline` トレイトの実装（`specialize` によりパイプライン記述子を構築）
/// ----------------------------------------------------------------------------


/// ----------------------------------------------------------------------------
/// `CustomMeshPipeline` リソース
///
/// Bevy 標準の `MeshPipeline`（ビュー・モデル・メッシュ用バインドグループレイアウト等を
/// 保持する標準パイプライン雛形）と、カスタムシェーダーの `Handle<Shader>` を
/// 1つのリソースにまとめた構造体。
///
/// `SpecializedMeshPipeline` トレイトを実装するための「元になるパイプライン情報」
/// として機能します。
/// ----------------------------------------------------------------------------
#[derive(Resource)]
pub struct CustomMeshPipeline {

    /// Bevy 標準のメッシュパイプライン。
    /// ビューレイアウト（View bind group layout）、モデル行列レイアウト（Model bind group
    /// layout）など、レンダーパイプライン構築に必要な共通レイアウトを提供する。
    mesh_pipeline: MeshPipeline,

    /// カスタムシェーダーのアセットハンドル。
    /// `asset_server.load(SHADER_ASSET_PATH)` で読み込まれ、頂点シェーダー・フラグメント
    /// シェーダーの両方で使用される。
    shader_handle: Handle<Shader>,

}


/// ----------------------------------------------------------------------------
/// `init_custom_mesh_pipeline` システム
///
/// `RenderStartup` スケジュールで実行され、`CustomMeshPipeline` リソースを
/// レンダーワールドに挿入します。
///
/// システムパラメータ:
///   - `mut commands: Commands` — リソース挿入用
///   - `asset_server: Res<AssetServer>` — シェーダーアセットの非同期読み込み
///   - `mesh_pipeline: Res<MeshPipeline>` — Bevy 標準メッシュパイプライン（参照）
///
/// 処理の流れ:
///   1. `asset_server.load(SHADER_ASSET_PATH)` でカスタムシェーダー（`.wesl`）を読み込み、
///      `Handle<Shader>` を取得する。
///  2. `mesh_pipeline.clone()` で標準パイプラインを複製し、`CustomMeshPipeline` を構築。
///  3. `commands.insert_resource(...)` でレンダーワールドリソースとして登録する。
///
/// 注意: `Mesh` パイプラインは `RenderStartup` の `MeshPipelineSystems` セットで初期化される
/// ため、`.after(MeshPipelineSystems)` で順序を指定する必要がある（`custom_mesh_annotated.rs`
/// 側のプラグイン登録で指定済み）。
/// ----------------------------------------------------------------------------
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


/// ----------------------------------------------------------------------------
/// `SpecializedMeshPipeline` トレイト実装
///
/// `CustomMeshPipeline` に対して `SpecializedMeshPipeline` を実装し、
/// メッシュの頂点レイアウトやトポロジーに応じて `RenderPipelineDescriptor` を
/// 動的に生成する。
///
/// トレイト定義場所: `bevy_render::render_resource::SpecializedMeshPipeline`
///
/// 関連型:
///   - `type Key = MeshPipelineKey` — 特殊化のキー。メッシュのプリミティブトポロジー、
///     インデックス形式、MSAAサンプル数、ターゲットフォーマットなどをエンコードする。
///     `queue.rs` で `MeshPipelineKey::from_primitive_topology_and_strip_index(...)` で構築される。
///
/// メソッド:
///   - `specialize(&self, mesh_key, layout) -> Result<RenderPipelineDescriptor, ...>`
///     メッシュ頂点バッファレイアウトに基づいてパイプライン記述子を組み立てる。
/// ----------------------------------------------------------------------------
impl SpecializedMeshPipeline for CustomMeshPipeline {

    type Key = MeshPipelineKey;

    // メッシュのレイアウト情報に基づいてパイプライン定義をカスタマイズする
    fn specialize(

        &self,
        mesh_key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,

    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {

        // --- シェーダ定義（shader_defs）と頂点属性リストの構築 ----------------

        let mut shader_defs = Vec::new();

        let mut vertex_attributes = Vec::new();

        // 位置属性 ATTRIBUTE_POSITION の検証とアライメント設定
        // `Mesh::ATTRIBUTE_POSITION` は頂点位置（vec3）の属性名定数。
        // `layout.0.contains(...)` で、このメッシュが位置属性を持つか判定。
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {

            // `MeshAttributeCompressionFlags::COMPRESS_POSITION`:
            // 位置属性が圧縮フォーマット（例: 16bit浮動小数点）で格納されているか。
            // 圧縮済みの場合、シェーダー側でデコード用マクロを有効にするため
            // シェーダ定義 "VERTEX_POSITIONS_COMPRESSED" を追加する。
            if layout.0.get_attribute_compression().contains(MeshAttributeCompressionFlags::COMPRESS_POSITION) {

                shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());

            }

            // `at_shader_location(0)`: 頂点シェーダーの `location(0)` にバインドするよう指定。
            // シェーダー側の `in` 変数のロケーションと一致させる必要がある。
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));

        }

        // カラー属性を持っているものを検出し、シェーダー定義を有効にする
        // `Mesh::ATTRIBUTE_COLOR` は頂点カラー（vec4）の属性名定数。
        // 位置と同様に `contains` で存在を確認し、持っていれば
        // シェーダ定義 "VERTEX_COLORS" を有効にし、ロケーション 1 を割り当てる。
        //
        // !! 注意: ロケーション番号をシェーダー側と一致させないと、
        // 頂点カラーが正しく渡らず表示がおかしくなる。過去にこの書き損じで
        // カラーが表示されなかった教訓あり。
        if layout.0.contains(Mesh::ATTRIBUTE_COLOR) {
            shader_defs.push("VERTEX_COLORS".into());
            // シェーダーのロケーションと合致させる
            vertex_attributes.push(Mesh::ATTRIBUTE_COLOR.at_shader_location(1));
        }


        // --- 頂点バッファレイアウトの自動抽出 --------------------------------

        // `layout.0.get_layout(&vertex_attributes)?`
        //   - 集められた頂点属性リストから、自動的に `VertexBufferLayout` を生成する。
        //   - 各属性のフォーマット（float32x3 など）、オフセット、ステップモードを
        //     `MeshVertexBufferLayoutRef` 内の情報から導出。
        //   - 失敗（属性が未定義など）の場合は `?` により `Err` を伝播。
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;


        // --- ビューレイアウトの取得 ------------------------------------------

        // `self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey::from(mesh_key))`
        //   - `MeshPipeline` が保持するビューバインドグループレイアウトを取得。
        //   - `MeshPipelineViewLayoutKey` は `mesh_key` から変換され、ビュー用の
        //      uniform バインドグループレイアウト（カメラ行列等）を識別する。
        //   - 戻り値の `view_layout` には `main_layout`（メイン）と `empty_layout`（空）が含まれる。
        let view_layout = self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey::from(mesh_key));


        // --- RenderPipelineDescriptor の構築 ---------------------------------

        Ok(RenderPipelineDescriptor {

            // パイプラインのデバッグ用ラベル
            label: Some("Specialized Mesh Pipeline".into()),

            // バインドグループレイアウトのリスト（インデックス順）
            layout: vec![
                view_layout.main_layout,   // bind group 0 : View（カメラ・ビュー行列等）
                view_layout.empty_layout,  // bind group 1 : Material（ここでは空のマテリアル）
                self.mesh_pipeline.mesh_layouts.model_only.clone(), // bind group 2 : Model Transform（モデル行列）
            ],

            // --- 頂点ステージ ------------------------------------------------
            vertex: VertexState {
                shader: self.shader_handle.clone(),          // 使用するシェーダー
                shader_defs: shader_defs.clone(),            // シェーダー定義マクロ（条件コンパイル用）
                buffers: vec![vertex_buffer_layout],         // 動的抽出した頂点バッファレイアウト
                ..default()
            },

            // --- フラグメントステージ ----------------------------------------
            fragment: Some(FragmentState {
                shader: self.shader_handle.clone(),
                shader_defs,
                targets: vec![Some(ColorTargetState {
                    format: mesh_key.target_format(),        // レンダーターゲットのピクセルフォーマット
                    blend: None,                             // ブレンドなし（不透明）
                    write_mask: ColorWrites::ALL,            // 全チャネル書き込み許可
                })],
                ..default()
            }
            ),

            // --- プリミティブステート ----------------------------------------
            primitive: PrimitiveState {
                topology: mesh_key.primitive_topology(),     // トポロジー（三角形リスト等）
                strip_index_format: mesh_key.strip_index_format(), // ストリップインデックス形式
                front_face: FrontFace::Ccw,                  // 前面を反時計回りとする
                cull_mode: Some(Face::Back),                 // 背面カリング有効
                polygon_mode: PolygonMode::Fill,             // 塗りつぶしモード
                ..default()
            },

            // --- 深度ステンシルステート --------------------------------------
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,               // Bevy 0.20 の標準3D深度フォーマット
                depth_write_enabled: Some(true),             // 深度書き込み有効
                depth_compare: Some(CompareFunction::GreaterEqual), // 奥行き比較関数
                stencil: default(),                          // ステンシル未使用
                bias: default(),                             // 深度バイアス未使用
            }),

            // --- マルチサンプリング -------------------------------------------
            multisample: MultisampleState {
                count: mesh_key.msaa_samples(),              // MSAAサンプル数（mesh_keyから）
                ..default()
            },
            ..default()

        }

        )
    }
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `Resource` (bevy_ecs::resource): レンダーワールドやメインワールドで
//   共有されるリソースを示すトレイト。
// - `SpecializedMeshPipeline` (bevy_render::render_resource::SpecializedMeshPipeline):
//   メッシュの頂点レイアウト等に応じて `RenderPipelineDescriptor` を動的に
//   生成するトレイト。`type Key` で特殊化キーを、`specialize` で記述子を返す。
// - `SpecializedMeshPipelines<P>` (bevy_render::render_resource):
//   `SpecializedMeshPipeline` の特殊化結果をキャッシュするリソース。
//   `specialize(&pipeline_cache, &pipeline, key, layout)` でパイプラインIDを取得。
// - `SpecializedMeshPipelineError` (bevy_render::render_resource):
//   `specialize` のエラー型。
// - `MeshPipeline` (bevy_pbr): ビュー・モデル・メッシュ用バインドグループ
//   レイアウトを保持するBevy標準メッシュパイプライン。
// - `MeshPipelineKey` (bevy_pbr): メッシュ特殊化のキー。トポロジー、インデックス
//   形式、MSAA数、ターゲットフォーマット等をエンコード。
//   - `target_format()`, `primitive_topology()`, `strip_index_format()`, `msaa_samples()`
// - `MeshPipelineViewLayoutKey` (bevy_pbr): ビューレイアウトのキー。
//   `MeshPipelineViewLayoutKey::from(mesh_key)` で生成。
// - `MeshVertexBufferLayoutRef` (bevy_render::mesh): 頂点バッファレイアウト参照。
//   `contains()`, `get_attribute_compression()`, `get_layout(&attrs)` を持つ。
// - `Mesh::ATTRIBUTE_POSITION` / `Mesh::ATTRIBUTE_COLOR` (bevy_render::mesh):
//   頂点属性の定数。`at_shader_location(n)` でシェーダーロケーションを指定。
// - `MeshAttributeCompressionFlags` (bevy_render::mesh):
//   頂点属性の圧縮フラグ（`COMPRESS_POSITION` など）。
// - `RenderPipelineDescriptor` (bevy_render::render_resource):
//   グラフィックスパイプラインの完全な記述子（layout, vertex, fragment,
//   primitive, depth_stencil, multisample等）。
// - `VertexState` / `FragmentState` (bevy_render::render_resource):
//   頂点・フラグメントシェーダーの状態。`shader` (Handle<Shader>),
//   `shader_defs` (Vec<String>), `buffers` / `targets` を持つ。
// - `ColorTargetState` (bevy_render::render_resource): カラーレンダーターゲットの
//   フォーマット・ブレンド・書き込みマスク。
// - `PrimitiveState` (bevy_render::render_resource): トポロジー、カリング、ポリゴンモード等。
// - `DepthStencilState` (bevy_render::render_resource): 深度・ステンシル設定。
//   `CORE_3D_DEPTH_FORMAT` は Bevy 0.20 の標準3D深度フォーマット。
// - `MultisampleState` (bevy_render::render_resource): MSAAサンプル数等。
// - `ColorWrites::ALL` (bevy_render::render_resource): 全カラーチャネル書き込み許可。
// - `Handle<Shader>` (bevy_asset): シェーダーアセットへのハンドル。`.wesl`（Bevy 0.20 標準）。
//
// Bevy 0.20 変更点に関する補足:
// - WESL がシェーダーの標準言語となり、naga_oil プリプロセッサは廃止。
//   シェーダー拡張子は `.wesl`（本プロジェクトでは `SHADER_ASSET_PATH` で指定）。
// - Extraction がワールド汎用化されたが、本ファイルはレンダーリソースの定義に
//   関わるため、直接的な変更点は少ない。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/specializedmesh.rs` のモジュール宣言を差し替え:
//
//    mod pipeline_annotated;   // 追加
//    // mod pipeline;           // 削除またはコメントアウト
//
// 2. `use pipeline::{...}` は `use pipeline_annotated::{...}` に差し替えます。
//
// 3. 元の `pipeline.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
