use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{Result, anyhow};

use crate::aabb::AABB;
use crate::io::point_attributes::{PointField, PointSchema};
use crate::io::normal_encoding;
use crate::point::Point;
use crate::vector3::Vector3;

use super::PointReader;

/// 二进制点数据读取器
///
/// 根据 PointSchema 描述的二进制格式，从文件读取Point数据。
/// 支持读取单个文件或整个目录中的所有二进制文件。
pub struct BINPointReader {
    readers: Vec<BufReader<File>>,
    current_reader_index: usize,
    bounds: AABB,
    scale: f64,
    schema: PointSchema,
    buffer: Vec<u8>,
}

impl BINPointReader {
    /// 创建新的二进制点读取器
    ///
    /// # 参数
    /// - `path` - 文件或目录路径
    /// - `bounds` - 点云的边界框
    /// - `scale` - 坐标的缩放因子（从整数转换为浮点数时使用）
    /// - `schema` - 点的二进制结构描述
    ///
    /// # 错误
    /// 如果路径不存在、无法打开文件或schema为空，返回错误
    pub fn new(
        path: impl AsRef<Path>,
        bounds: AABB,
        scale: f64,
        schema: PointSchema,
    ) -> Result<Self> {
        let path = path.as_ref();

        if schema.is_empty() {
            return Err(anyhow!("Point schema cannot be empty"));
        }

        let mut files = Vec::new();

        if path.is_dir() {
            // 递归读取目录中的所有文件
            for entry in path.read_dir()? {
                let entry = entry?;
                let file_path = entry.path();
                if file_path.is_file() {
                    files.push(file_path);
                }
            }
        } else if path.is_file() {
            files.push(path.to_path_buf());
        } else {
            return Err(anyhow!("Path does not exist: {:?}", path));
        }

        if files.is_empty() {
            return Err(anyhow!("No files found at {:?}", path));
        }

        let mut readers = Vec::new();
        for file_path in files {
            let file = File::open(&file_path)?;
            readers.push(BufReader::new(file));
        }

        let byte_size = schema.byte_size();
        Ok(BINPointReader {
            readers,
            current_reader_index: 0,
            bounds,
            scale,
            schema,
            buffer: vec![0u8; byte_size],
        })
    }

    /// 从当前读取器读取下一个点的数据
    fn read_next_point_data(&mut self) -> Result<Option<Vec<u8>>> {
        while self.current_reader_index < self.readers.len() {
            let reader = &mut self.readers[self.current_reader_index];
            match reader.read_exact(&mut self.buffer) {
                Ok(()) => return Ok(Some(self.buffer.clone())),
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    // 当前文件读完了，尝试下一个
                    self.current_reader_index += 1;
                }
                Err(e) => return Err(anyhow!("Failed to read from file: {}", e)),
            }
        }
        Ok(None)
    }

    /// 将二进制缓冲区解析为Point对象
    fn parse_point(&self, data: &[u8]) -> Result<Point> {
        if data.len() != self.schema.byte_size() {
            return Err(anyhow!(
                "Invalid data size: expected {}, got {}",
                self.schema.byte_size(),
                data.len()
            ));
        }

        let mut point = Point::new();

        for (i, &field) in self.schema.fields().iter().enumerate() {
            let offset = self.schema.field_offset(i).unwrap();
            let field_data = &data[offset..offset + field.byte_size()];

            match field {
                PointField::PositionCartesian => {
                    let x = i32::from_le_bytes([
                        field_data[0],
                        field_data[1],
                        field_data[2],
                        field_data[3],
                    ]) as f64;
                    let y = i32::from_le_bytes([
                        field_data[4],
                        field_data[5],
                        field_data[6],
                        field_data[7],
                    ]) as f64;
                    let z = i32::from_le_bytes([
                        field_data[8],
                        field_data[9],
                        field_data[10],
                        field_data[11],
                    ]) as f64;

                    point.position = Vector3::new(
                        x * self.scale + self.bounds.min.x,
                        y * self.scale + self.bounds.min.y,
                        z * self.scale + self.bounds.min.z,
                    );
                }
                PointField::ColorPacked => {
                    point.color = (field_data[0], field_data[1], field_data[2]);
                }
                PointField::Intensity => {
                    point.intensity = u16::from_le_bytes([field_data[0], field_data[1]]);
                }
                PointField::Classification => {
                    point.classification = field_data[0];
                }
                PointField::ReturnNumber => {
                    point.return_number = field_data[0];
                }
                PointField::NumberOfReturns => {
                    point.number_of_returns = field_data[0];
                }
                PointField::SourceId => {
                    point.point_source_id = u16::from_le_bytes([field_data[0], field_data[1]]);
                }
                PointField::GpsTime => {
                    point.gps_time = f64::from_le_bytes([
                        field_data[0],
                        field_data[1],
                        field_data[2],
                        field_data[3],
                        field_data[4],
                        field_data[5],
                        field_data[6],
                        field_data[7],
                    ]);
                }
                PointField::Normal => {
                    let x = f32::from_le_bytes([
                        field_data[0],
                        field_data[1],
                        field_data[2],
                        field_data[3],
                    ]);
                    let y = f32::from_le_bytes([
                        field_data[4],
                        field_data[5],
                        field_data[6],
                        field_data[7],
                    ]);
                    let z = f32::from_le_bytes([
                        field_data[8],
                        field_data[9],
                        field_data[10],
                        field_data[11],
                    ]);
                    point.normal = (x, y, z);
                }
                PointField::NormalOct16 => {
                    let bx = field_data[0] as u8;
                    let by = field_data[1] as u8;
                    point.normal = normal_encoding::decode_normal_oct16(bx, by);
                }
                PointField::NormalSpheremapped => {
                    let bx = field_data[0] as u8;
                    let by = field_data[1] as u8;
                    point.normal = normal_encoding::decode_normal_spheremapped(bx, by);
                }
            }
        }

        Ok(point)
    }
}

impl PointReader for BINPointReader {
    fn bounds(&self) -> AABB {
        self.bounds
    }

    fn read_points(&mut self, n: u64) -> Result<Vec<Point>> {
        let mut points = Vec::new();
        for _ in 0..n {
            match self.read_next_point_data()? {
                Some(data) => {
                    let point = self.parse_point(&data)?;
                    points.push(point);
                }
                None => break,
            }
        }
        Ok(points)
    }

    fn read_points_into(&mut self, n: u64, points: &mut Vec<Point>) -> Result<u64> {
        let mut count = 0;
        for _ in 0..n {
            match self.read_next_point_data()? {
                Some(data) => {
                    let point = self.parse_point(&data)?;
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

    #[test]
    fn test_bin_point_reader_creation() {
        let bounds = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);

        // 这个测试只验证创建时的错误处理
        // 真实的文件测试需要实际的二进制文件
        let result = BINPointReader::new("/nonexistent/path", bounds, 0.01, schema);
        assert!(result.is_err());
    }
}
