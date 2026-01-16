use std::fs::File;
use std::io::Write;
use std::path::Path;

use anyhow::{Result, anyhow};

use crate::aabb::AABB;
use crate::io::io_trait::PointWriter;
use crate::io::normal_encoding;
use crate::io::point_attributes::{PointField, PointSchema};
use crate::point::Point;

/// 二进制点数据写入器
///
/// 根据 PointSchema 描述的二进制格式，将Point数据写入文件。
/// 支持坐标量化和多种法向量编码方式。
pub struct BINPointWriter {
    file: File,
    bounds: AABB,
    scale: f64,
    schema: PointSchema,
    point_count: u64,
}

impl BINPointWriter {
    /// 创建新的二进制点写入器
    ///
    /// # 参数
    /// - `path` - 输出文件路径
    /// - `bounds` - 点云的边界框
    /// - `scale` - 坐标的缩放因子（从浮点数转换为整数时使用）
    /// - `schema` - 点的二进制结构描述
    ///
    /// # 错误
    /// 如果无法创建或打开文件，返回错误
    pub fn new(
        path: impl AsRef<Path>,
        bounds: AABB,
        scale: f64,
        schema: PointSchema,
    ) -> Result<Self> {
        if schema.is_empty() {
            return Err(anyhow!("Point schema cannot be empty"));
        }

        let file = File::create(path)?;

        Ok(BINPointWriter {
            file,
            bounds,
            scale,
            schema,
            point_count: 0,
        })
    }

    // /// 创建新的二进制点写入器，仅指定schema（不需要边界框）
    // pub fn new(path: impl AsRef<Path>, schema: PointSchema) -> Result<Self> {
    //     if schema.is_empty() {
    //         return Err(anyhow!("Point schema cannot be empty"));
    //     }

    //     let file = File::create(path)?;

    //     // 使用默认的边界框和缩放因子
    //     Ok(BINPointWriter {
    //         file,
    //         bounds: AABB::from_min_max(
    //             crate::vector3::Vector3::new(0.0, 0.0, 0.0),
    //             crate::vector3::Vector3::new(1.0, 1.0, 1.0),
    //         ),
    //         scale: 1.0,
    //         schema,
    //         point_count: 0,
    //     })
    // }

    /// 将点坐标从浮点数转换为整数
    fn quantize_position(pos: f64, min: f64, scale: f64) -> i32 {
        ((pos - min) / scale) as i32
    }
}

impl BINPointWriter {
    /// 关闭写入器并刷新所有数据到文件
    pub fn close(&mut self) -> Result<()> {
        self.file.flush()?;
        Ok(())
    }

    /// 获取已写入的点数
    pub fn point_count(&self) -> u64 {
        self.point_count
    }
}

impl PointWriter for BINPointWriter {
    fn write(&mut self, point: &Point) -> Result<()> {
        // 按schema定义的顺序写入字段
        for &field in self.schema.fields() {
            match field {
                PointField::PositionCartesian => {
                    let x =
                        Self::quantize_position(point.position.x, self.bounds.min.x, self.scale);
                    let y =
                        Self::quantize_position(point.position.y, self.bounds.min.y, self.scale);
                    let z =
                        Self::quantize_position(point.position.z, self.bounds.min.z, self.scale);

                    self.file.write_all(&x.to_le_bytes())?;
                    self.file.write_all(&y.to_le_bytes())?;
                    self.file.write_all(&z.to_le_bytes())?;
                }
                PointField::ColorPacked => {
                    let (r, g, b) = point.color;
                    self.file.write_all(&[r, g, b, 255])?;
                }
                PointField::Intensity => {
                    self.file.write_all(&point.intensity.to_le_bytes())?;
                }
                PointField::Classification => {
                    self.file.write_all(&[point.classification])?;
                }
                PointField::ReturnNumber => {
                    self.file.write_all(&[point.return_number])?;
                }
                PointField::NumberOfReturns => {
                    self.file.write_all(&[point.number_of_returns])?;
                }
                PointField::SourceId => {
                    self.file.write_all(&point.point_source_id.to_le_bytes())?;
                }
                PointField::GpsTime => {
                    self.file.write_all(&point.gps_time.to_le_bytes())?;
                }
                PointField::Normal => {
                    let (nx, ny, nz) = point.normal;
                    self.file.write_all(&nx.to_le_bytes())?;
                    self.file.write_all(&ny.to_le_bytes())?;
                    self.file.write_all(&nz.to_le_bytes())?;
                }
                PointField::NormalSpheremapped => {
                    let (nx, ny, nz) = point.normal;
                    let (bx, by) = normal_encoding::encode_normal_spheremapped(nx, ny, nz);
                    self.file.write_all(&[bx, by])?;
                }
                PointField::NormalOct16 => {
                    let (nx, ny, nz) = point.normal;
                    let (bx, by) = normal_encoding::encode_normal_oct16(nx, ny, nz);
                    self.file.write_all(&[bx, by])?;
                }
            }
        }

        // 写入额外字节
        if !point.extra_bytes.is_empty() {
            self.file.write_all(&point.extra_bytes)?;
        }

        self.point_count += 1;
        Ok(())
    }

    fn write_points(&mut self, points: &Vec<Point>) -> Result<()> {
        for point in points {
            self.write(point)?;
        }
        Ok(())
    }
}

impl Drop for BINPointWriter {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::point::Point;
    use crate::vector3::Vector3;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn get_test_file_path() -> PathBuf {
        let dir = std::env::temp_dir();
        let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        dir.join(format!("test_bin_writer_points_{}.bin", count))
    }

    #[test]
    fn test_quantize_position() {
        assert_eq!(BINPointWriter::quantize_position(0.0, 0.0, 1.0), 0);
        assert_eq!(BINPointWriter::quantize_position(10.0, 0.0, 1.0), 10);
        assert_eq!(BINPointWriter::quantize_position(5.5, 0.0, 1.0), 5);
    }

    #[test]
    fn test_bin_point_writer_creation() {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);

        let result = BINPointWriter::new(&path, bounds, 0.01, schema);
        assert!(result.is_ok());

        // 清理测试文件
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_write_single_point() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );

        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);
        schema.add_field(PointField::ColorPacked);

        let mut writer = BINPointWriter::new(&path, bounds, 0.01, schema)?;

        let point = Point::from_position_color(10.0, 20.0, 30.0, 255, 128, 64);
        writer.write(&point)?;

        writer.close()?;

        assert_eq!(writer.point_count(), 1);

        // 验证文件存在且有内容
        let metadata = fs::metadata(&path)?;
        assert!(metadata.len() > 0);

        // 清理测试文件
        fs::remove_file(&path)?;
        Ok(())
    }

    #[test]
    fn test_write_multiple_points() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );

        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);
        schema.add_field(PointField::Intensity);

        let mut writer = BINPointWriter::new(&path, bounds, 0.01, schema)?;

        // 写入5个点
        for i in 0..5 {
            let mut point =
                Point::from_position((i as f64) * 10.0, (i as f64) * 20.0, (i as f64) * 30.0);
            point.intensity = (i * 100) as u16;
            writer.write(&point)?;
        }

        writer.close()?;

        assert_eq!(writer.point_count(), 5);

        // 验证文件大小
        let metadata = fs::metadata(&path)?;
        // 每个点: 12字节(位置) + 2字节(强度) = 14字节
        assert_eq!(metadata.len(), 5 * 14);

        // 清理测试文件
        let _ = fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn test_write_with_normal_oct16() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );

        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);
        schema.add_field(PointField::NormalOct16);

        let mut writer = BINPointWriter::new(&path, bounds, 0.01, schema)?;

        let mut point = Point::from_position(10.0, 20.0, 30.0);
        point.normal = (0.577, 0.577, 0.577); // 45度向上的向量
        writer.write(&point)?;

        writer.close()?;

        assert_eq!(writer.point_count(), 1);

        // 验证文件大小
        let metadata = fs::metadata(&path)?;
        // 每个点: 12字节(位置) + 2字节(法向量Oct16) = 14字节
        assert_eq!(metadata.len(), 14);

        // 清理测试文件
        let _ = fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn test_round_trip_write_read() -> Result<()> {
        use crate::io::{BINPointReader, PointReader};

        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1000.0, 1000.0, 1000.0),
        );

        // 创建schema并写入点
        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);
        schema.add_field(PointField::ColorPacked);
        schema.add_field(PointField::Intensity);
        schema.add_field(PointField::NormalOct16);

        let original_points = vec![
            {
                let mut p = Point::from_position_color(100.0, 200.0, 300.0, 255, 128, 64);
                p.intensity = 1000;
                p.normal = (0.577, 0.577, 0.577);
                p
            },
            {
                let mut p = Point::from_position_color(500.0, 600.0, 700.0, 200, 150, 100);
                p.intensity = 2000;
                p.normal = (-0.707, 0.0, 0.707);
                p
            },
        ];

        // 写入点到文件
        {
            let mut writer = BINPointWriter::new(&path, bounds.clone(), 0.1, schema.clone())?;
            writer.write_points(&original_points)?;
            writer.close()?;
        }

        // 从文件读取点
        let mut reader = BINPointReader::new(&path, bounds.clone(), 0.1, schema.clone())?;
        let read_points = reader.read_points(2)?;

        // 验证数据
        assert_eq!(read_points.len(), 2);

        // 验证位置（由于量化，不能精确相等）
        for i in 0..2 {
            assert!((read_points[i].position.x - original_points[i].position.x).abs() < 1.0);
            assert!((read_points[i].position.y - original_points[i].position.y).abs() < 1.0);
            assert!((read_points[i].position.z - original_points[i].position.z).abs() < 1.0);
        }

        // 验证颜色（完全相等）
        for i in 0..2 {
            assert_eq!(read_points[i].color, original_points[i].color);
        }

        // 验证强度（完全相等）
        for i in 0..2 {
            assert_eq!(read_points[i].intensity, original_points[i].intensity);
        }

        // 验证法向量（由于Oct16编码，允许一定误差）
        for i in 0..2 {
            let (nx, ny, nz): (f32, f32, f32) = read_points[i].normal;
            let (ox, oy, oz): (f32, f32, f32) = original_points[i].normal;
            assert!((nx - ox).abs() < 0.2);
            assert!((ny - oy).abs() < 0.2);
            assert!((nz - oz).abs() < 0.2);
        }

        // 清理测试文件
        let _ = fs::remove_file(&path);
        Ok(())
    }
}
