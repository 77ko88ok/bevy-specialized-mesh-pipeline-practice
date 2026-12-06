//! `specialized_mesh_pipeline_annotated.wesl`
//!
//! `specialized_mesh_pipeline.rs` 用の WESL (WGSL) シェーダー。
//! 条件付きコンパイル（@if）を用いてメッシュの頂点カラーや位置圧縮を動的に切り替えます。

import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip
};

/// 【入力頂点構造体: Vertex】
/// 特殊化パイプラインから渡される頂点属性。
struct Vertex {
    /// GPUインスタンス描画用の組み込みインデックス
    @builtin(instance_index) instance_index: u32,

    /// 条件付き属性: 位置座標圧縮時の定義切り替え
    @if(VERTEX_POSITIONS_COMPRESSED)
    @location(0) compressed_position: vec4<f32>,
    @else
    @location(0) position: vec3<f32>,

    /// 条件付き属性: 頂点カラーが含まれているか判定
    @if(VERTEX_COLORS)
    @location(1) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @if(VERTEX_COLORS)
    @location(1) color: vec3<f32>,
};

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    
    // インスタンスインデックスに基づきモデル変換行列（Transform）を取得
    var world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);

@if(VERTEX_POSITIONS_COMPRESSED) {
    let mesh_metadata = bevy_pbr::render::mesh_functions::get_metadata(vertex.instance_index);
    let vertex_position = bevy_render::utils::decompress_vertex_position(
        vertex.compressed_position, 
        mesh_metadata.aabb_center, 
        mesh_metadata.aabb_half_extents
    );
}
@else {
    let vertex_position = vertex.position;
}

    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex_position, 1.0));
    out.clip_position = position_world_to_clip(out.world_position.xyz);

    @if(VERTEX_COLORS)
    out.color = vertex.color.rgb;

    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // 頂点カラーが存在する場合はその色を出力、存在しない場合は白（1.0, 1.0, 1.0）へフォールバック
    @if(VERTEX_COLORS)
    let color = in.color;
    @else
    let color = vec3<f32>(1.0, 1.0, 1.0);

    return vec4(color, 1.0);
}
