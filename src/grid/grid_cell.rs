use crate::vector3::Vector3;

/// GridCell 存储点和对相邻单元格的引用
/// 生命周期 'a 表示这些引用的生命周期与 SparseGrid 绑定
#[derive(Debug)]
pub struct GridCell<'a> {
    pub points: Vec<Vector3>,
    pub neighbours: Vec<&'a GridCell<'a>>,
}

impl<'a> GridCell<'a> {
    /// 创建一个新的空 GridCell
    pub fn new() -> Self {
        GridCell {
            points: Vec::new(),
            neighbours: Vec::with_capacity(26), // 最多 26 个邻居（3x3x3 - 1）
        }
    }

    /// 添加一个点到单元格
    pub fn add(&mut self, p: Vector3) {
        self.points.push(p);
    }

    /// 检查给定点是否与单元格中所有点的距离都大于给定的平方距离
    pub fn is_distant(&self, p: &Vector3, squared_spacing: f64) -> bool {
        for point in &self.points {
            if p.squared_distance_to(point) < squared_spacing {
                return false;
            }
        }
        true
    }
}

impl<'a> Default for GridCell<'a> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_cell_add() {
        let mut cell = GridCell::new();
        cell.add(Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(cell.points.len(), 1);
    }

    #[test]
    fn test_is_distant() {
        let mut cell = GridCell::new();
        cell.add(Vector3::new(0.0, 0.0, 0.0));

        let p1 = Vector3::new(0.5, 0.0, 0.0);
        let p2 = Vector3::new(10.0, 0.0, 0.0);

        // squared_spacing = 1.0, 所以距离平方 < 1.0 就不远
        assert!(!cell.is_distant(&p1, 1.0)); // 0.25 < 1.0
        assert!(cell.is_distant(&p2, 1.0)); // 100.0 >= 1.0
    }
}
