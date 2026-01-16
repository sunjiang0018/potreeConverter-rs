use std::fmt;

use crate::vector3::Vector3;

/// 点云数据点结构
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub position: Vector3,
    pub color: (u8, u8, u8),
    pub normal: (f32, f32, f32),
    pub intensity: u16,
    pub classification: u8,
    pub return_number: u8,
    pub number_of_returns: u8,
    pub point_source_id: u16,
    pub gps_time: f64,
    pub extra_bytes: Vec<u8>,
}

impl Point {
    /// 创建默认点
    pub fn new() -> Self {
        Point {
            position: Vector3::new(0.0, 0.0, 0.0),
            color: (255, 255, 255),
            normal: (0.0, 0.0, 0.0),
            intensity: 0,
            classification: 0,
            return_number: 0,
            number_of_returns: 0,
            point_source_id: 0,
            gps_time: 0.0,
            extra_bytes: Vec::new(),
        }
    }

    /// 从位置创建点
    pub fn from_position(x: f64, y: f64, z: f64) -> Self {
        Point {
            position: Vector3::new(x, y, z),
            ..Default::default()
        }
    }

    /// 从位置和颜色创建点
    pub fn from_position_color(x: f64, y: f64, z: f64, r: u8, g: u8, b: u8) -> Self {
        Point {
            position: Vector3::new(x, y, z),
            color: (r, g, b),
            ..Default::default()
        }
    }
}

impl Default for Point {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_creation() {
        let p1 = Point::from_position(1.0, 2.0, 3.0);
        assert_eq!(p1.position, Vector3::new(1.0, 2.0, 3.0));

        let p2 = Point::from_position_color(1.0, 2.0, 3.0, 255, 128, 64);
        assert_eq!(p2.color, (255, 128, 64));
    }
}
