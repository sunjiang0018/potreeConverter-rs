mod aabb;
mod grid;
mod io;
mod point;
mod vector3;

use crate::aabb::AABB;
use crate::grid::SparseGrid;
use crate::vector3::Vector3;

fn main() {
    let aabb = AABB::from_min_max(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(100.0, 100.0, 100.0),
    );

    let _grid = SparseGrid::new(aabb, 1.0);

    // 使用BINPointReader示例:
    //
    // use io::reader::{BINPointReader, PointField, PointSchema};
    //
    // // 创建点的二进制结构描述
    // let mut schema = PointSchema::new();
    // schema.add_field(PointField::PositionCartesian);   // 位置 (3x i32)
    // schema.add_field(PointField::ColorPacked);         // RGBA颜色 (4x u8)
    // schema.add_field(PointField::Intensity);           // 强度 (u16)
    //
    // // 创建读取器
    // let mut reader = BINPointReader::new(
    //     "path/to/points.bin",
    //     aabb,
    //     0.01,  // 缩放因子
    //     schema
    // )?;
    //
    // // 读取点
    // let points = reader.read_points(1000)?;
    //
    // // 或者使用迭代器
    // let reader = BINPointReader::new(
    //     "path/to/points.bin",
    //     aabb,
    //     0.01,
    //     schema
    // )?;
    //
    // for point in reader.into_iter() {
    //     println!("{}", point);
    // }
}
