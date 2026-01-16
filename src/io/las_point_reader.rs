use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use las::Reader;

use crate::aabb::AABB;
use crate::io::io_trait::PointReader;
use crate::point::Point;
use crate::vector3::Vector3;

/// 内部LAS文件读取器
struct LIBLASReader {
    reader: Reader,
    color_scale: u16,
    points_read: u64,
    total_points: u64,
}

impl LIBLASReader {
    /// 创建新的LAS读取器
    fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        let mut reader = Reader::from_path(path_ref)?;

        // 获取总点数
        let total_points = reader.header().number_of_points();

        // 检测颜色缩放因子（1或256）
        // 读取前1000个点或所有点来判断颜色是8位还是16位
        let mut color_scale = 1u16;

        let check_count = 1_000_000.min(total_points);
        for _ in 0..check_count {
            if let Ok(Some(point)) = reader.read_point() {
                if let Some(color) = point.color {
                    if color.red > 255 || color.green > 255 || color.blue > 255 {
                        color_scale = 256;
                        break;
                    }
                }
            } else {
                break;
            }
        }

        // 重新创建 reader，因为我们已经读取了一些点
        let reader = Reader::from_path(path_ref)?;

        Ok(LIBLASReader {
            reader,
            color_scale,
            points_read: 0,
            total_points,
        })
    }

    /// 读取下一个点
    fn read_point(&mut self) -> Result<Option<Point>> {
        if self.points_read >= self.total_points {
            return Ok(None);
        }

        match self.reader.read_point()? {
            Some(las_point) => {
                self.points_read += 1;

                // 转换为我们的Point类型
                let mut point = Point::new();

                // 设置坐标
                point.position = Vector3::new(las_point.x, las_point.y, las_point.z);

                // 设置颜色
                if let Some(color) = las_point.color {
                    let r = (color.red / self.color_scale) as u8;
                    let g = (color.green / self.color_scale) as u8;
                    let b = (color.blue / self.color_scale) as u8;

                    // 防止颜色缩放估计错误
                    point.color = (
                        if r > 255 { r / 2 } else { r },
                        if g > 255 { g / 2 } else { g },
                        if b > 255 { b / 2 } else { b },
                    );
                }

                // 设置强度
                point.intensity = las_point.intensity;

                // 设置分类
                point.classification = las_point.classification.into();

                // 设置返回信息
                point.return_number = las_point.return_number;
                point.number_of_returns = las_point.number_of_returns;

                // 设置点源ID
                point.point_source_id = las_point.point_source_id;

                // 设置GPS时间
                if let Some(gps_time) = las_point.gps_time {
                    point.gps_time = gps_time;
                }

                // 设置额外字节
                if !las_point.extra_bytes.is_empty() {
                    point.extra_bytes = las_point.extra_bytes;
                }

                Ok(Some(point))
            }
            None => Ok(None),
        }
    }

    /// 获取边界框
    fn get_aabb(&self) -> AABB {
        let bounds = &self.reader.header().bounds();
        AABB::from_min_max(
            Vector3::new(bounds.min.x, bounds.min.y, bounds.min.z),
            Vector3::new(bounds.max.x, bounds.max.y, bounds.max.z),
        )
    }

    /// 获取点数
    fn num_points(&self) -> u64 {
        self.total_points
    }

    /// 获取缩放因子
    fn get_scale(&self) -> Vector3 {
        let transforms = &self.reader.header().transforms();
        Vector3::new(transforms.x.scale, transforms.y.scale, transforms.z.scale)
    }
}

/// LAS/LAZ点云读取器
///
/// 支持读取单个文件或目录中的所有LAS/LAZ文件
pub struct LASPointReader {
    aabb: AABB,
    files: Vec<PathBuf>,
    current_file_index: usize,
    current_reader: Option<LIBLASReader>,
}

impl LASPointReader {
    /// 创建新的LAS点云读取器
    ///
    /// # 参数
    /// - `path` - LAS/LAZ文件路径或包含这些文件的目录
    ///
    /// # 返回
    /// 成功时返回读取器实例，失败时返回错误
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let mut files = Vec::new();

        // 检查是目录还是文件
        if path.is_dir() {
            // 查找目录中所有的.las和.laz文件
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let file_path = entry.path();

                if file_path.is_file() {
                    if let Some(ext) = file_path.extension() {
                        let ext_str = ext.to_string_lossy().to_lowercase();
                        if ext_str == "las" || ext_str == "laz" {
                            files.push(file_path);
                        }
                    }
                }
            }
        } else {
            files.push(path.to_path_buf());
        }

        if files.is_empty() {
            return Err(anyhow!("No LAS/LAZ files found in path: {:?}", path));
        }

        // 读取所有文件的边界框
        let mut aabb = AABB::default();
        for file in &files {
            let reader = LIBLASReader::new(file)?;
            let file_aabb = reader.get_aabb();
            aabb.update_with_point(&file_aabb.min);
            aabb.update_with_point(&file_aabb.max);
        }

        // 打开第一个文件
        let current_reader = Some(LIBLASReader::new(&files[0])?);

        Ok(LASPointReader {
            aabb,
            files,
            current_file_index: 0,
            current_reader,
        })
    }

    /// 获取总点数
    pub fn num_points(&self) -> u64 {
        if let Some(ref reader) = self.current_reader {
            reader.num_points()
        } else {
            0
        }
    }

    /// 获取缩放因子
    pub fn get_scale(&self) -> Vector3 {
        if let Some(ref reader) = self.current_reader {
            reader.get_scale()
        } else {
            Vector3::new(1.0, 1.0, 1.0)
        }
    }

    /// 读取下一个点
    fn read_next_point(&mut self) -> Result<Option<Point>> {
        if let Some(ref mut reader) = self.current_reader {
            match reader.read_point()? {
                Some(point) => Ok(Some(point)),
                None => {
                    // 当前文件读完，尝试打开下一个文件
                    self.current_file_index += 1;
                    if self.current_file_index < self.files.len() {
                        self.current_reader =
                            Some(LIBLASReader::new(&self.files[self.current_file_index])?);
                        self.read_next_point()
                    } else {
                        Ok(None)
                    }
                }
            }
        } else {
            Ok(None)
        }
    }
}

impl PointReader for LASPointReader {
    fn bounds(&self) -> AABB {
        self.aabb.clone()
    }

    fn read_points(&mut self, n: u64) -> Result<Vec<Point>> {
        let mut points = Vec::with_capacity(n as usize);
        for _ in 0..n {
            match self.read_next_point()? {
                Some(point) => points.push(point),
                None => break,
            }
        }
        Ok(points)
    }

    fn read_points_into(&mut self, n: u64, points: &mut Vec<Point>) -> Result<u64> {
        let mut count = 0u64;
        for _ in 0..n {
            match self.read_next_point()? {
                Some(point) => {
                    points.push(point);
                    count += 1;
                }
                None => break,
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 注意：这些测试需要实际的LAS文件来运行
    // 在实际环境中，您需要准备测试文件

    #[test]
    fn test_las_reader_creation() {
        // 这个测试需要一个实际的LAS文件
        // let path = "test_data/sample.las";
        // let reader = LASPointReader::new(path);
        // assert!(reader.is_ok());
    }

    #[test]
    fn test_las_reader_bounds() {
        // let path = "test_data/sample.las";
        // let reader = LASPointReader::new(path).unwrap();
        // let bounds = reader.bounds();
        // assert!(bounds.max.x > bounds.min.x);
    }
}
