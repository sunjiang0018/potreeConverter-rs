use crate::{aabb::AABB, point::Point};
use anyhow::Result;

pub trait PointReader {
    fn bounds(&self) -> AABB;

    fn read_points(&mut self, n: u64) -> Result<Vec<Point>>;

    fn read_points_into(&mut self, n: u64, points: &mut Vec<Point>) -> Result<u64>;

    /// 返回一个迭代器，用于遍历所有的点
    fn points(self) -> PointReaderIterator<Self>
    where
        Self: Sized,
    {
        PointReaderIterator::new(self)
    }
}

pub trait PointWriter {
    fn write(&mut self, point: &Point) -> Result<()>;

    fn write_points(&mut self, points: &Vec<Point>) -> Result<()>;
}

/// Point 迭代器 - 从 PointReader 中逐个读取 Point
///
/// 这个迭代器封装了 PointReader，每次调用 next() 时读取一个点。
pub struct PointReaderIterator<T: PointReader> {
    reader: T,
    buffer: Vec<Point>,
    buffer_index: usize,
    batch_size: u64,
    done: bool,
}

impl<T: PointReader> PointReaderIterator<T> {
    /// 创建新的 PointReaderIterator
    ///
    /// # 参数
    /// - `reader` - 实现了 PointReader trait 的读取器
    ///
    /// # 示例
    /// ```ignore
    /// let reader = MyPointReader::new();
    /// let iter = PointReaderIterator::new(reader);
    /// for point in iter {
    ///     println!("{}", point);
    /// }
    /// ```
    pub fn new(reader: T) -> Self {
        PointReaderIterator {
            reader,
            buffer: Vec::new(),
            buffer_index: 0,
            batch_size: 1024, // 每次批量读取1024个点
            done: false,
        }
    }

    /// 创建新的 PointReaderIterator，指定批量读取大小
    pub fn with_batch_size(reader: T, batch_size: u64) -> Self {
        PointReaderIterator {
            reader,
            buffer: Vec::new(),
            buffer_index: 0,
            batch_size,
            done: false,
        }
    }

    /// 获取读取器的边界框
    pub fn bounds(&self) -> AABB {
        self.reader.bounds()
    }

    /// 消费迭代器并返回底层的读取器
    pub fn into_reader(self) -> T {
        self.reader
    }

    /// 获取底层读取器的不可变引用
    pub fn reader(&self) -> &T {
        &self.reader
    }

    /// 获取底层读取器的可变引用
    pub fn reader_mut(&mut self) -> &mut T {
        &mut self.reader
    }
}

impl<T: PointReader> Iterator for PointReaderIterator<T> {
    type Item = Point;

    fn next(&mut self) -> Option<Self::Item> {
        // 如果缓冲区还有点，直接返回
        if self.buffer_index < self.buffer.len() {
            let point = self.buffer[self.buffer_index].clone();
            self.buffer_index += 1;
            return Some(point);
        }

        // 如果已经到达末尾，返回None
        if self.done {
            return None;
        }

        // 尝试读取下一批点
        match self.reader.read_points(self.batch_size) {
            Ok(points) => {
                if points.is_empty() {
                    self.done = true;
                    None
                } else {
                    self.buffer = points;
                    self.buffer_index = 1; // 返回第一个点，下标设为1
                    Some(self.buffer[0].clone())
                }
            }
            Err(_) => {
                self.done = true;
                None
            }
        }
    }
}
