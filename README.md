# Potree GridCell 和 SparseGrid 的 Rust 实现

这是将 C++ 的 Potree `GridCell`、`GridIndex` 和 `SparseGrid` 类转换为 Rust 的实现，使用生命周期标注来处理对象之间的互相引用关系。

## 📋 项目结构

```
src/
├── main.rs           # 示例和测试代码
├── grid_index.rs     # GridIndex 实现
├── point.rs          # Vector3 和 AABB 实现
├── grid_cell.rs      # GridCell 实现
└── sparse_grid.rs    # SparseGrid 实现
```

## 🎯 核心设计

### 生命周期标注

本实现的核心特性是使用 Rust 的生命周期标注来管理对象引用：

```rust
pub struct GridCell<'a> {
    pub points: Vec<Vector3>,
    pub neighbours: Vec<&'a GridCell<'a>>,  // 引用其他 GridCell
}

pub struct SparseGrid<'a> {
    cells: HashMap<i64, GridCell<'a>>,
    // ... 其他字段
}
```

**关键点：**

- `GridCell` 和 `SparseGrid` 的生命周期参数 `'a` 确保所有引用都绑定到 `SparseGrid` 的生命周期
- `GridCell` 可以安全地引用其他 `GridCell`，因为它们都存储在同一个 `SparseGrid` 中
- 当 `SparseGrid` 被销毁时，所有 `GridCell` 及其引用关系都会自动清理

### 内存安全保证

虽然实现中使用了 `unsafe` 代码来建立双向引用（绕过借用检查器），但我们通过以下方式保证内存安全：

1. **固定存储**：所有 `GridCell` 存储在 `HashMap` 中，一旦创建就不会移动
2. **不删除**：在 `GridCell` 的生命周期内，永远不会从 `HashMap` 中删除它们
3. **生命周期绑定**：所有引用的生命周期都绑定到 `SparseGrid`

## 🔄 从 C++ 到 Rust 的转换

### GridIndex

**C++:**

```cpp
class GridIndex {
public:
    int i, j, k;
};
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridIndex {
    pub i: i32,
    pub j: i32,
    pub k: i32,
}
```

### GridCell

**C++:**

```cpp
class GridCell {
public:
    vector<Vector3<double>> points;
    vector<GridCell*> neighbours;  // 原始指针
    SparseGrid *grid;
};
```

**Rust:**

```rust
pub struct GridCell<'a> {
    pub points: Vec<Vector3>,
    pub neighbours: Vec<&'a GridCell<'a>>,  // 生命周期标注的引用
}
```

**变化：**

- 移除了 `grid` 指针（不需要反向引用）
- 原始指针 `GridCell*` 变为生命周期引用 `&'a GridCell<'a>`
- 更安全的内存管理

### SparseGrid

**C++:**

```cpp
class SparseGrid : public unordered_map<long long, GridCell*> {
    AABB aabb;
    int width, height, depth;
    double squaredSpacing;
};
```

**Rust:**

```rust
pub struct SparseGrid<'a> {
    cells: HashMap<i64, GridCell<'a>>,
    pub aabb: AABB,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub squared_spacing: f64,
    pub num_accepted: usize,
}
```

**变化：**

- 不继承 `HashMap`，而是包含它作为字段
- 使用 `i64` 作为 key（而不是 `long long`）
- 添加了 `num_accepted` 计数器

## 🚀 主要功能

### 1. 点云空间划分

```rust
let aabb = AABB::new(
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(100.0, 100.0, 100.0),
);
let mut grid = SparseGrid::new(aabb, 2.0);
```

### 2. 添加点（带距离检查）

```rust
let p = Vector3::new(10.0, 10.0, 10.0);
if grid.add(p) {
    println!("点已添加");
} else {
    println!("点太近，被拒绝");
}
```

### 3. 邻居检查

`GridCell` 自动建立与相邻单元格的双向引用关系，可以快速检查点是否与邻近区域的点保持足够距离。

### 4. 预检查

```rust
if grid.will_be_accepted(&p) {
    // 点会被接受
}
```

## 📊 性能特点

- **O(1)** 的单元格查找（使用 HashMap）
- **O(27)** 的邻居检查（最多 3×3×3 - 1 = 26 个邻居）
- **惰性创建**：单元格只在需要时创建
- **内存高效**：稀疏网格只存储有点的单元格

## 🔧 使用示例

```rust
use point::{Vector3, AABB};
use sparse_grid::SparseGrid;

fn main() {
    // 创建 100×100×100 的空间，间距 2.0
    let aabb = AABB::new(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(100.0, 100.0, 100.0),
    );
    let mut grid = SparseGrid::new(aabb, 2.0);

    // 添加点
    grid.add(Vector3::new(10.0, 10.0, 10.0));
    grid.add(Vector3::new(20.0, 20.0, 20.0));

    println!("接受的点数: {}", grid.num_accepted);
    println!("单元格数: {}", grid.cell_count());
}
```

## 🧪 测试

运行测试：

```bash
cargo test
```

运行示例：

```bash
cargo run
```

## 📝 关键差异总结

| 特性     | C++ 实现             | Rust 实现                                |
| -------- | -------------------- | ---------------------------------------- |
| 指针管理 | 原始指针 `GridCell*` | 生命周期引用 `&'a GridCell<'a>`          |
| 内存安全 | 手动管理             | 编译时保证                               |
| 所有权   | 不明确               | 明确（`SparseGrid` 拥有所有 `GridCell`） |
| 引用关系 | 运行时检查           | 编译时检查                               |
| 继承     | 继承 `unordered_map` | 组合方式                                 |

## ⚠️ Unsafe 代码说明

实现中使用了 `unsafe` 代码来建立 `GridCell` 之间的双向引用。这是必要的，因为：

1. Rust 的借用检查器不允许同时持有同一个 `HashMap` 的可变和不可变引用
2. 我们需要在添加新单元格时建立与邻居的双向引用

**安全保证：**

- 所有 `GridCell` 存储在 `HashMap` 中，位置固定
- 在引用存在期间，不会删除或移动任何 `GridCell`
- 所有引用的生命周期都绑定到 `SparseGrid`

## 🎓 学习要点

这个实现展示了：

1. **生命周期标注**的实际应用
2. 如何在 Rust 中实现**自引用结构**
3. **Unsafe 代码**的正确使用
4. 从 **C++ 到 Rust** 的转换模式
5. **所有权和借用**的实践

## 📚 参考

- [Potree](https://github.com/potree/PotreeConverter) - 原始 C++ 实现
- [Rust 生命周期](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Unsafe Rust](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
