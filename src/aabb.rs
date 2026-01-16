use std::fmt;

use crate::vector3::Vector3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AABB {
    pub min: Vector3,
    pub max: Vector3,
    pub size: Vector3,
}

impl AABB {
    /// 创建默认的AABB（min为最大值，max为最小值，用于逐步更新）
    pub fn new() -> Self {
        AABB {
            min: Vector3::from_scalar(f64::MAX),
            max: Vector3::from_scalar(f64::MIN),
            size: Vector3::from_scalar(f64::MAX),
        }
    }

    /// 从最小点和最大点创建AABB
    pub fn from_min_max(min: Vector3, max: Vector3) -> Self {
        AABB {
            min,
            max,
            size: max - min,
        }
    }

    /// 检查点是否在AABB内部
    pub fn is_inside(&self, p: &Vector3) -> bool {
        self.min.x <= p.x
            && p.x <= self.max.x
            && self.min.y <= p.y
            && p.y <= self.max.y
            && self.min.z <= p.z
            && p.z <= self.max.z
    }

    /// 用一个点更新AABB
    pub fn update_with_point(&mut self, point: &Vector3) {
        self.min.x = self.min.x.min(point.x);
        self.min.y = self.min.y.min(point.y);
        self.min.z = self.min.z.min(point.z);

        self.max.x = self.max.x.max(point.x);
        self.max.y = self.max.y.max(point.y);
        self.max.z = self.max.z.max(point.z);

        self.size = self.max - self.min;
    }

    /// 用另一个AABB更新当前AABB
    pub fn update_with_aabb(&mut self, aabb: &AABB) {
        self.update_with_point(&aabb.min);
        self.update_with_point(&aabb.max);
    }

    /// 将AABB调整为立方体（使用最大边长）
    pub fn make_cubic(&mut self) {
        let max_size = self.size.max_value();
        self.max = self.min + max_size;
        self.size = self.max - self.min;
    }
}

impl Default for AABB {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for AABB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "min: {}\nmax: {}\nsize: {}",
            self.min, self.max, self.size
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aabb_operations() {
        let min = Vector3::new(0.0, 0.0, 0.0);
        let max = Vector3::new(10.0, 10.0, 10.0);
        let mut aabb = AABB::from_min_max(min, max);

        assert!(aabb.is_inside(&Vector3::new(5.0, 5.0, 5.0)));
        assert!(!aabb.is_inside(&Vector3::new(15.0, 5.0, 5.0)));

        aabb.update_with_point(&Vector3::new(20.0, 5.0, 5.0));
        assert_eq!(aabb.max.x, 20.0);

        let mut aabb2 =
            AABB::from_min_max(Vector3::new(0.0, 0.0, 0.0), Vector3::new(10.0, 5.0, 3.0));
        aabb2.make_cubic();
        assert_eq!(aabb2.size.x, 10.0);
        assert_eq!(aabb2.size.y, 10.0);
        assert_eq!(aabb2.size.z, 10.0);
    }
}
