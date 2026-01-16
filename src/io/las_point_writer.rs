use std::path::Path;

use anyhow::Result;
use las::{Builder, Vector, Writer, header, raw};

use crate::aabb::AABB;
use crate::io::io_trait::PointWriter;
use crate::point::Point;

/// LAS/LAZ点云写入器
///
/// 使用las crate写入LAS或LAZ格式的点云文件
pub struct LASPointWriter {
    writer: Writer<std::io::BufWriter<std::fs::File>>,
    aabb: AABB,
    scale: f64,
}

impl LASPointWriter {
    /// 创建新的LAS点云写入器
    ///
    /// # 参数
    /// - `path` - 输出文件路径（.las或.laz）
    /// - `aabb` - 点云的边界框
    /// - `scale` - 坐标的缩放因子
    ///
    /// # 返回
    /// 成功时返回写入器实例，失败时返回错误
    pub fn new(path: impl AsRef<Path>, aabb: AABB, scale: f64) -> Result<Self> {
        let path = path.as_ref();

        let mut builder = Builder::from((1, 2));
        builder.transforms.x.scale = scale;
        builder.transforms.y.scale = scale;
        builder.transforms.z.scale = scale;
        builder.transforms.x.offset = aabb.min.x;
        builder.transforms.y.offset = aabb.min.y;
        builder.transforms.z.offset = aabb.min.z;

        builder.generating_software = String::from("potree-rs");
        builder.point_format.has_color = true;
        builder.point_format.is_compressed = match path.extension().and_then(|s| s.to_str()) {
            Some("laz") => true,
            _ => false,
        };

        let header = builder.into_header()?;

        // 创建writer
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let writer = Writer::new(file, header)?;

        Ok(LASPointWriter {
            writer,
            aabb,
            scale,
        })
    }

    /// 获取已写入的点数
    pub fn point_count(&self) -> u64 {
        self.writer.header().number_of_points()
    }
}

impl PointWriter for LASPointWriter {
    fn write(&mut self, point: &Point) -> Result<()> {
        // 写入点
        self.writer.write_point(point.clone().into())?;
        Ok(())
    }

    fn write_points(&mut self, points: &Vec<Point>) -> Result<()> {
        for point in points {
            self.write(point)?;
        }
        Ok(())
    }
}

impl Into<las::Point> for Point {
    fn into(self) -> las::Point {
        las::Point {
            x: self.position.x,
            y: self.position.y,
            z: self.position.z,
            intensity: self.intensity,
            return_number: self.return_number,
            number_of_returns: self.number_of_returns,
            point_source_id: self.point_source_id,
            gps_time: Some(self.gps_time),
            classification: las::point::Classification::new(self.classification).unwrap(),
            color: Some(las::Color {
                red: (self.color.0 as u16),
                green: (self.color.1 as u16),
                blue: (self.color.2 as u16),
            }),
            extra_bytes: self.extra_bytes,
            ..Default::default()
        }
    }
}

impl Drop for LASPointWriter {
    fn drop(&mut self) {
        self.writer.close().ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector3::Vector3;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn get_test_file_path() -> std::path::PathBuf {
        let dir = std::env::temp_dir();
        let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        dir.join(format!("test_las_writer_{}.las", count))
    }

    #[test]
    fn test_las_writer_creation() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );

        let writer = LASPointWriter::new(&path, bounds, 0.01)?;
        assert_eq!(writer.point_count(), 0);

        // 清理
        let _ = std::fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn test_write_single_point() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );

        let mut writer = LASPointWriter::new(&path, bounds, 0.01)?;

        let point = Point::from_position_color(10.0, 20.0, 30.0, 255, 128, 64);
        writer.write(&point)?;

        assert_eq!(writer.point_count(), 1);

        // 验证文件存在
        assert!(path.exists());

        // 清理
        let _ = std::fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn test_write_multiple_points() -> Result<()> {
        let path = get_test_file_path();
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1000.0, 1000.0, 1000.0),
        );

        let mut writer = LASPointWriter::new(&path, bounds, 0.1)?;

        let points: Vec<Point> = (0..10)
            .map(|i| {
                let mut p = Point::from_position_color(
                    i as f64 * 10.0,
                    i as f64 * 20.0,
                    i as f64 * 30.0,
                    (i * 25) as u8,
                    (i * 20) as u8,
                    (i * 15) as u8,
                );
                p.intensity = (i * 100) as u16;
                p.classification = (i % 10) as u8;
                p
            })
            .collect();

        writer.write_points(&points)?;

        assert_eq!(writer.point_count(), 10);

        // 清理
        let _ = std::fs::remove_file(&path);
        Ok(())
    }
}
