# Kitchen studies · A single door at frame 60

[Watch the comparison](../../docs/media/README.md) · [First shot](../../docs/quickstart.md) · [Project home](../../README.md)

1. Open a copy of [Kitchen-A.blend](Kitchen-A.blend). Choose **Shot.01** and set frame **60**. The camera is at 31 mm.
2. Select `Tall_03`, the third tall door from the left. Try “Change only this door to olive green. Keep the thickness, reveals, lighting and camera unchanged.” Compare from the same frame, then undo.
3. Open the prepared comparison [Kitchen-B.blend](Kitchen-B.blend). The door is named `Tall_03_Renamed` to test identity across a rename. The original part ID remains intact. You can compare these files without a model request.

Both projects contain 47 meshes. Their transforms and geometry agree. The finish changes from Oak to Olive. The 120-frame camera paths match at 24 fps and 960 × 540. These scenes have no external texture dependency. The [license notes](../../docs/licensing.md) cover sample use.

## 厨房返工联调样例

复制 [Kitchen-A.blend](Kitchen-A.blend) 后打开工作副本，切到摄影机 Shot.01 的第 60 帧。选中左侧高柜从左数第三扇门 Tall_03，发送“只把这扇门的饰面换成灰绿色，保留厚度、门缝、灯光和机位”。在同帧检查结果，再撤销并复核。

[Kitchen-B.blend](Kitchen-B.blend) 是预制对照。门板材质由 Oak 变为 Olive，并特意改名为 Tall_03_Renamed，以验证改名后的定位。实际返工无需改名。两份文件中该门的 `part_id` 都是 `017855fb576b418fbb3f9af4da5c684e`。

用 Blender 4.3.2 重新打开两份副本核对。47 个网格各有唯一编号，逐项比较时只有上述门板的名称和材质分配不同。网格顶点、变换、尺寸和灯光一致。摄影机焦距 31 mm，位置关键帧在第 1、120 帧，朝向由 Track To 约束控制。两版 120 帧的摄影机世界矩阵与焦距逐帧一致。画幅 960 × 540，24 fps，共 5 秒。材质无需外部贴图，输出路径相对工程为 `//renders/`。样例只验证工程数据，未运行真实 Agent。

| 文件 | SHA-256 |
| --- | --- |
| Kitchen-A.blend | `393456f31dfd6ece6ee7a829c2c24032c9eb776e1d47f7b154fa19c51a386c48` |
| Kitchen-B.blend | `c17089a8055368a203380a217a549004afbfee27f0d1766c43575823ec461c46` |
