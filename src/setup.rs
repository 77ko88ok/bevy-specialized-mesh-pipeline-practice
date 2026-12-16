use bevy_specialized_mesh_pipeline_practice::*;

use crate::specializedmesh::custom_mesh::CustomRenderedEntity;

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {

    // position, colorをもつカスタムメッシュ
    // 単純なサンプルとして３つの三角形を作成する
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