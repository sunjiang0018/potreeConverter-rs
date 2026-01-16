pub mod extra_bytes;
pub mod io_trait;
pub mod las_point_reader;
pub mod las_point_writer;
pub mod normal_encoding;
pub mod point_attributes;
pub mod reader_bin;
pub mod writer_bin;

pub use extra_bytes::{ExtraBytesRecord, ExtraType, extra_type_from_id};
pub use io_trait::{PointReader, PointReaderIterator, PointWriter};
pub use las_point_reader::LASPointReader;
pub use las_point_writer::LASPointWriter;
pub use normal_encoding::{
    decode_normal_oct16, decode_normal_spheremapped, encode_normal_oct16,
    encode_normal_spheremapped,
};
pub use point_attributes::{PointField, PointSchema};
pub use reader_bin::BINPointReader;
pub use writer_bin::BINPointWriter;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aabb::AABB;
    use crate::point::Point;
    use crate::vector3::Vector3;
    use anyhow::Result;

    /// 用于测试的模拟 PointReader
    struct MockPointReader {
        points: Vec<Point>,
    }

    impl MockPointReader {
        fn new(points: Vec<Point>) -> Self {
            MockPointReader { points }
        }
    }

    impl PointReader for MockPointReader {
        fn bounds(&self) -> AABB {
            AABB::from_min_max(
                Vector3::new(0.0, 0.0, 0.0),
                Vector3::new(100.0, 100.0, 100.0),
            )
        }

        fn read_points(&mut self, n: u64) -> Result<Vec<Point>> {
            let n = n as usize;
            let points: Vec<Point> = self.points.drain(0..n.min(self.points.len())).collect();
            Ok(points)
        }

        fn read_points_into(&mut self, n: u64, points: &mut Vec<Point>) -> Result<u64> {
            let n = n as usize;
            let len = n.min(self.points.len());
            points.extend(self.points.drain(0..len));
            Ok(len as u64)
        }
    }

    #[test]
    fn test_point_reader_iterator_creation() {
        let points = vec![
            Point::from_position(0.0, 0.0, 0.0),
            Point::from_position(1.0, 1.0, 1.0),
            Point::from_position(2.0, 2.0, 2.0),
        ];

        let reader = MockPointReader::new(points);
        let iter = reader.points();

        assert_eq!(iter.bounds().min, Vector3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_point_reader_iterator_next() {
        let points = vec![
            Point::from_position(0.0, 0.0, 0.0),
            Point::from_position(1.0, 1.0, 1.0),
        ];

        let reader = MockPointReader::new(points);
        let mut iter = reader.points();

        let first = iter.next();
        assert!(first.is_some());
        assert_eq!(first.unwrap().position, Vector3::new(0.0, 0.0, 0.0));

        let second = iter.next();
        assert!(second.is_some());
        assert_eq!(second.unwrap().position, Vector3::new(1.0, 1.0, 1.0));

        let third = iter.next();
        assert!(third.is_none());
    }

    #[test]
    fn test_point_reader_iterator_collect() {
        let points = vec![
            Point::from_position(0.0, 0.0, 0.0),
            Point::from_position(1.0, 1.0, 1.0),
            Point::from_position(2.0, 2.0, 2.0),
        ];

        let reader = MockPointReader::new(points.clone());
        let iter = reader.points();
        let collected: Vec<Point> = iter.collect();

        assert_eq!(collected.len(), 3);
        assert_eq!(collected[0].position, Vector3::new(0.0, 0.0, 0.0));
        assert_eq!(collected[1].position, Vector3::new(1.0, 1.0, 1.0));
        assert_eq!(collected[2].position, Vector3::new(2.0, 2.0, 2.0));
    }

    #[test]
    fn test_point_reader_iterator_for_loop() {
        let points = vec![
            Point::from_position(0.0, 0.0, 0.0),
            Point::from_position(1.0, 1.0, 1.0),
            Point::from_position(2.0, 2.0, 2.0),
        ];

        let reader = MockPointReader::new(points);
        let iter = reader.points();

        let mut count = 0;
        for _point in iter {
            count += 1;
        }

        assert_eq!(count, 3);
    }

    #[test]
    fn test_point_reader_iterator_with_batch_size() {
        let points = vec![
            Point::from_position(0.0, 0.0, 0.0),
            Point::from_position(1.0, 1.0, 1.0),
            Point::from_position(2.0, 2.0, 2.0),
            Point::from_position(3.0, 3.0, 3.0),
        ];

        let reader = MockPointReader::new(points);
        let iter = PointReaderIterator::with_batch_size(reader, 2); // 每次读取2个点
        let collected: Vec<Point> = iter.collect();

        assert_eq!(collected.len(), 4);
    }
}
