/// 代表Point序列化二进制结构中的一个字段
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointField {
    /// 位置 (3x i32, 12字节)
    PositionCartesian,
    /// RGBA颜色 (4x u8, 4字节)
    ColorPacked,
    /// 强度 (u16, 2字节)
    Intensity,
    /// 分类 (u8, 1字节)
    Classification,
    /// 回波编号 (u8, 1字节)
    ReturnNumber,
    /// 回波总数 (u8, 1字节)
    NumberOfReturns,
    /// 点源ID (u16, 2字节)
    SourceId,
    /// GPS时间 (f64, 8字节)
    GpsTime,
    /// 法向量 (3x f32, 12字节)
    Normal,
    /// 球形映射法向量 (2x i8, 2字节)
    NormalSpheremapped,
    /// Oct16法向量 (2x i8, 2字节)
    NormalOct16,
}

impl PointField {
    /// 获取该字段在二进制流中的字节大小
    pub fn byte_size(self) -> usize {
        match self {
            PointField::PositionCartesian => 12,
            PointField::ColorPacked => 4,
            PointField::Intensity => 2,
            PointField::Classification => 1,
            PointField::ReturnNumber => 1,
            PointField::NumberOfReturns => 1,
            PointField::SourceId => 2,
            PointField::GpsTime => 8,
            PointField::Normal => 12,
            PointField::NormalSpheremapped => 2,
            PointField::NormalOct16 => 2,
        }
    }

    /// 获取字段名称
    pub fn name(self) -> &'static str {
        match self {
            PointField::PositionCartesian => "POSITION_CARTESIAN",
            PointField::ColorPacked => "RGBA",
            PointField::Intensity => "intensity",
            PointField::Classification => "classification",
            PointField::ReturnNumber => "return_number",
            PointField::NumberOfReturns => "number_of_returns",
            PointField::SourceId => "source_id",
            PointField::GpsTime => "gps_time",
            PointField::Normal => "NORMAL",
            PointField::NormalSpheremapped => "NORMAL_SPHEREMAPPED",
            PointField::NormalOct16 => "NORMAL_OCT16",
        }
    }

    /// 从字段名称解析
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "POSITION_CARTESIAN" => Some(PointField::PositionCartesian),
            "RGBA" => Some(PointField::ColorPacked),
            "intensity" => Some(PointField::Intensity),
            "classification" => Some(PointField::Classification),
            "return_number" => Some(PointField::ReturnNumber),
            "number_of_returns" => Some(PointField::NumberOfReturns),
            "source_id" => Some(PointField::SourceId),
            "gps_time" => Some(PointField::GpsTime),
            "NORMAL" => Some(PointField::Normal),
            "NORMAL_SPHEREMAPPED" => Some(PointField::NormalSpheremapped),
            "NORMAL_OCT16" => Some(PointField::NormalOct16),
            _ => None,
        }
    }
}

/// 代表Point序列化二进制结构的完整描述
/// 定义二进制流中包含哪些字段及其排列顺序
#[derive(Debug, Clone)]
pub struct PointSchema {
    fields: Vec<PointField>,
    byte_size: usize,
}

impl PointSchema {
    /// 创建空的点模式
    pub fn new() -> Self {
        PointSchema {
            fields: Vec::new(),
            byte_size: 0,
        }
    }

    /// 添加一个字段
    pub fn add_field(&mut self, field: PointField) {
        self.byte_size += field.byte_size();
        self.fields.push(field);
    }

    /// 添加多个字段
    pub fn add_fields(&mut self, fields: impl IntoIterator<Item = PointField>) {
        for field in fields {
            self.add_field(field);
        }
    }

    /// 获取字段个数
    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    /// 判断是否为空
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// 获取所有字段的总字节大小（一个点占用的字节数）
    pub fn byte_size(&self) -> usize {
        self.byte_size
    }

    /// 获取所有字段
    pub fn fields(&self) -> &[PointField] {
        &self.fields
    }

    /// 获取字段迭代器
    pub fn iter(&self) -> impl Iterator<Item = &PointField> {
        self.fields.iter()
    }

    /// 根据字段名称查找
    pub fn find_field(&self, name: &str) -> Option<(usize, PointField)> {
        self.fields
            .iter()
            .enumerate()
            .find(|&(_, field)| field.name() == name)
            .map(|(idx, &field)| (idx, field))
    }

    /// 获取指定索引的字段
    pub fn get_field(&self, index: usize) -> Option<PointField> {
        self.fields.get(index).copied()
    }

    /// 计算指定字段在二进制流中的字节偏移量
    pub fn field_offset(&self, index: usize) -> Option<usize> {
        if index >= self.fields.len() {
            return None;
        }
        let offset = self.fields[..index].iter().map(|f| f.byte_size()).sum();
        Some(offset)
    }

    /// 创建标准的点模式（包含所有主要字段）
    pub fn default_schema() -> Self {
        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian);
        schema.add_field(PointField::ColorPacked);
        schema.add_field(PointField::Intensity);
        schema.add_field(PointField::Classification);
        schema
    }
}

impl Default for PointSchema {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_field_byte_size() {
        assert_eq!(PointField::PositionCartesian.byte_size(), 12);
        assert_eq!(PointField::ColorPacked.byte_size(), 4);
        assert_eq!(PointField::Intensity.byte_size(), 2);
        assert_eq!(PointField::GpsTime.byte_size(), 8);
    }

    #[test]
    fn test_point_field_name() {
        assert_eq!(PointField::PositionCartesian.name(), "POSITION_CARTESIAN");
        assert_eq!(PointField::ColorPacked.name(), "RGBA");
    }

    #[test]
    fn test_point_field_from_name() {
        assert_eq!(
            PointField::from_name("POSITION_CARTESIAN"),
            Some(PointField::PositionCartesian)
        );
        assert_eq!(PointField::from_name("invalid"), None);
    }

    #[test]
    fn test_point_schema_offset() {
        let mut schema = PointSchema::new();
        schema.add_field(PointField::PositionCartesian); // offset: 0, size: 12
        schema.add_field(PointField::ColorPacked); // offset: 12, size: 4
        schema.add_field(PointField::Intensity); // offset: 16, size: 2

        assert_eq!(schema.field_offset(0), Some(0));
        assert_eq!(schema.field_offset(1), Some(12));
        assert_eq!(schema.field_offset(2), Some(16));
        assert_eq!(schema.byte_size(), 18);
    }

    #[test]
    fn test_default_schema() {
        let schema = PointSchema::default_schema();
        assert_eq!(schema.field_count(), 4);
        assert_eq!(schema.byte_size(), 12 + 4 + 2 + 1); // 19
    }
}
