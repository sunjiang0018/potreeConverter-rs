use std::collections::HashMap;

use crate::{
    aabb::AABB,
    grid::{grid_cell::GridCell, grid_index::GridIndex},
    vector3::Vector3,
};

const CELL_SIZE_FACTOR: f64 = 5.0;

/// SparseGrid 使用 HashMap 存储 GridCell
/// 生命周期 'a 确保所有 GridCell 的引用都绑定到 SparseGrid 的生命周期
pub struct SparseGrid<'a> {
    cells: HashMap<GridIndex, GridCell<'a>>,
    pub aabb: AABB,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub squared_spacing: f64,
    pub num_accepted: usize,
}

impl<'a> SparseGrid<'a> {
    /// 创建新的 SparseGrid
    pub fn new(aabb: AABB, spacing: f32) -> Self {
        let spacing = spacing as f64;
        let width = (aabb.size.x / (spacing * CELL_SIZE_FACTOR)) as i32;
        let height = (aabb.size.y / (spacing * CELL_SIZE_FACTOR)) as i32;
        let depth = (aabb.size.z / (spacing * CELL_SIZE_FACTOR)) as i32;

        SparseGrid {
            cells: HashMap::new(),
            aabb,
            width,
            height,
            depth,
            squared_spacing: spacing * spacing,
            num_accepted: 0,
        }
    }

    /// 根据点的位置计算 GridIndex
    fn calculate_grid_index(&self, p: &Vector3) -> GridIndex {
        let nx = ((self.width as f64) * (p.x - self.aabb.min.x) / self.aabb.size.x) as i32;
        let ny = ((self.height as f64) * (p.y - self.aabb.min.y) / self.aabb.size.y) as i32;
        let nz = ((self.depth as f64) * (p.z - self.aabb.min.z) / self.aabb.size.z) as i32;

        let i = nx.min(self.width - 1).max(0);
        let j = ny.min(self.height - 1).max(0);
        let k = nz.min(self.depth - 1).max(0);

        GridIndex::new(i, j, k)
    }

    /// 检查并创建单元格及其邻居关系
    fn check_cell(&mut self, index: &GridIndex) {
        if !self.cells.contains_key(index) {
            // 创建新单元格
            self.cells.insert(*index, GridCell::new());

            // 建立邻居关系
            self.establish_neighbour_relationships(index);
        }
    }

    /// 建立新单元格与现有邻居之间的双向引用关系
    fn establish_neighbour_relationships(&mut self, index: &GridIndex) {
        // 收集所有邻居的 key
        let mut neighbour_keys = Vec::new();

        for i in (index.i - 1).max(0)..=(index.i + 1).min(self.width - 1) {
            for j in (index.j - 1).max(0)..=(index.j + 1).min(self.height - 1) {
                for k in (index.k - 1).max(0)..=(index.k + 1).min(self.depth - 1) {
                    let neighbour_index = GridIndex::new(i, j, k);

                    if neighbour_index != *index && self.cells.contains_key(&neighbour_index) {
                        neighbour_keys.push(neighbour_index);
                    }
                }
            }
        }

        // 使用 unsafe 建立双向引用
        unsafe {
            let grid_ptr = self as *mut SparseGrid<'a>;

            // 获取新单元格的指针
            let new_cell_ptr = (*grid_ptr).cells.get_mut(index).unwrap() as *mut GridCell<'a>;

            // 为新单元格添加邻居引用，同时为邻居添加对新单元格的引用
            for neighbour_index in neighbour_keys {
                if let Some(neighbour) = (*grid_ptr).cells.get_mut(&neighbour_index) {
                    let neighbour_ptr = neighbour as *mut GridCell<'a>;

                    // 将邻居添加到新单元格
                    (*new_cell_ptr).neighbours.push(&*neighbour_ptr);

                    // 将新单元格添加到邻居
                    (*neighbour_ptr).neighbours.push(&*new_cell_ptr);
                }
            }
        }
    }

    /// 检查单元格及其邻居中的点是否都与给定点保持距离
    fn is_distant(&self, p: &Vector3, cell: &GridCell<'a>) -> bool {
        self.is_distant_in_cell_with_spacing(p, cell, self.squared_spacing)
    }

    /// 检查单元格及其邻居中的点是否都与给定点保持指定距离
    fn is_distant_in_cell_with_spacing(
        &self,
        p: &Vector3,
        cell: &GridCell<'a>,
        squared_spacing: f64,
    ) -> bool {
        if !cell.is_distant(p, squared_spacing) {
            return false;
        }

        for neighbour in &cell.neighbours {
            if !neighbour.is_distant(p, squared_spacing) {
                return false;
            }
        }

        true
    }

    /// 检查点是否会被接受（使用默认间距）
    pub fn will_be_accepted(&mut self, p: &Vector3) -> bool {
        self.will_be_accepted_with_spacing(p, self.squared_spacing)
    }

    /// 检查点是否会被接受（使用指定间距）
    pub fn will_be_accepted_with_spacing(&mut self, p: &Vector3, squared_spacing: f64) -> bool {
        let index = self.calculate_grid_index(p);
        self.check_cell(&index);

        let cell = self.cells.get(&index).unwrap();
        self.is_distant_in_cell_with_spacing(p, cell, squared_spacing)
    }

    /// 尝试添加点到网格，如果点与所有现有点保持足够距离则添加成功
    pub fn add(&mut self, p: Vector3) -> bool {
        let index = self.calculate_grid_index(&p);

        self.check_cell(&index);

        let cell = self.cells.get(&index).unwrap();

        // 检查是否可以添加
        let can_add = self.is_distant(&p, cell);

        if can_add {
            self.cells.get_mut(&index).unwrap().add(p);
            self.num_accepted += 1;
            true
        } else {
            false
        }
    }

    /// 添加点而不进行距离检查
    pub fn add_without_check(&mut self, p: Vector3) {
        let index = self.calculate_grid_index(&p);
        self.check_cell(&index);
        let cell = self.cells.get_mut(&index).unwrap();
        cell.add(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_grid_creation() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let grid = SparseGrid::new(aabb, 1.0);

        assert_eq!(grid.width, 20);
        assert_eq!(grid.height, 20);
        assert_eq!(grid.depth, 20);
        assert_eq!(grid.squared_spacing, 1.0);
    }

    #[test]
    fn test_add_points() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut grid = SparseGrid::new(aabb, 2.0);

        let p1 = Vector3::new(10.0, 10.0, 10.0);
        let p2 = Vector3::new(10.5, 10.0, 10.0); // 太近，应该被拒绝
        let p3 = Vector3::new(15.0, 15.0, 15.0); // 足够远，应该被接受

        assert!(grid.add(p1));
        assert!(!grid.add(p2)); // 距离 < 2.0
        assert!(grid.add(p3));

        assert_eq!(grid.num_accepted, 2);
    }

    #[test]
    fn test_grid_index_calculation() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let grid = SparseGrid::new(aabb, 1.0);

        let p = Vector3::new(50.0, 50.0, 50.0);
        let index = grid.calculate_grid_index(&p);

        assert_eq!(index.i, 10);
        assert_eq!(index.j, 10);
        assert_eq!(index.k, 10);
    }

    #[test]
    fn test_main_batch_add() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut grid = SparseGrid::new(aabb, 2.0);

        let test_points = vec![
            Vector3::new(30.0, 30.0, 30.0),
            Vector3::new(30.1, 30.0, 30.0), // too close
            Vector3::new(35.0, 35.0, 35.0),
            Vector3::new(40.0, 40.0, 40.0),
            Vector3::new(40.5, 40.5, 40.5), // too close
            Vector3::new(50.0, 50.0, 50.0),
        ];

        let mut added = 0usize;
        let mut rejected = 0usize;
        for p in test_points {
            if grid.add(p) {
                added += 1;
            } else {
                rejected += 1;
            }
        }

        assert_eq!(added, 4);
        assert_eq!(rejected, 2);
        assert_eq!(grid.num_accepted, 4);
    }

    #[test]
    fn test_main_will_be_accepted_and_add() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut grid = SparseGrid::new(aabb, 2.0);

        let p_test1 = Vector3::new(60.0, 60.0, 60.0);
        let p_test2 = Vector3::new(60.1, 60.0, 60.0);

        assert!(grid.will_be_accepted(&p_test1));
        assert!(grid.add(p_test1));
        assert!(!grid.will_be_accepted(&p_test2));
    }

    #[test]
    fn test_main_add_without_check() {
        let aabb = AABB::from_min_max(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(100.0, 100.0, 100.0),
        );
        let mut grid = SparseGrid::new(aabb, 2.0);

        grid.add_without_check(Vector3::new(70.0, 70.0, 70.0));
        grid.add_without_check(Vector3::new(70.1, 70.0, 70.0));
    }
}
