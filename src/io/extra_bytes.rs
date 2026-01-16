use std::collections::HashMap;

/// LAS 1.4 规范中的额外字节记录
/// 总共192字节
/// 参考: https://www.asprs.org/wp-content/uploads/2010/12/LAS_1_4_r13.pdf
#[repr(C)]
#[derive(Debug, Clone)]
pub struct ExtraBytesRecord {
    pub reserved: [u8; 2],
    pub data_type: u8,
    pub options: u8,
    pub name: [u8; 32],
    pub unused: [u8; 4],
    // 注意：这些实际上可能是double类型，但用i64表示
    pub no_data: [i64; 3], // 24字节 = 3*8
    pub min: [i64; 3],     // 24字节 = 3*8
    pub max: [i64; 3],     // 24字节 = 3*8
    pub scale: [f64; 3],   // 24字节 = 3*8
    pub offset: [f64; 3],  // 24字节 = 3*8
    pub description: [u8; 32],
}

impl ExtraBytesRecord {
    /// 获取记录的名称字符串
    pub fn name_str(&self) -> String {
        String::from_utf8_lossy(&self.name)
            .trim_end_matches('\0')
            .to_string()
    }

    /// 获取记录的描述字符串
    pub fn description_str(&self) -> String {
        String::from_utf8_lossy(&self.description)
            .trim_end_matches('\0')
            .to_string()
    }
}

/// 额外字节的数据类型信息
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraType {
    pub type_name: String,
    pub size: usize,
    pub num_elements: usize,
}

impl ExtraType {
    pub fn new(type_name: &str, size: usize, num_elements: usize) -> Self {
        ExtraType {
            type_name: type_name.to_string(),
            size,
            num_elements,
        }
    }
}

/// 从类型ID获取ExtraType
pub fn extra_type_from_id(id: u8) -> Option<ExtraType> {
    TYPE_TO_EXTRA_TYPE.get(&id).cloned()
}

lazy_static::lazy_static! {
    /// 类型ID到ExtraType的映射
    pub static ref TYPE_TO_EXTRA_TYPE: HashMap<u8, ExtraType> = {
        let mut m = HashMap::new();
        m.insert(0, ExtraType::new("undefined", 0, 1));
        m.insert(1, ExtraType::new("uint8", 1, 1));
        m.insert(2, ExtraType::new("int8", 1, 1));
        m.insert(3, ExtraType::new("uint16", 2, 1));
        m.insert(4, ExtraType::new("int16", 2, 1));
        m.insert(5, ExtraType::new("uint32", 4, 1));
        m.insert(6, ExtraType::new("int32", 4, 1));
        m.insert(7, ExtraType::new("uint64", 8, 1));
        m.insert(8, ExtraType::new("int64", 8, 1));
        m.insert(9, ExtraType::new("float", 4, 1));
        m.insert(10, ExtraType::new("double", 8, 1));
        m
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extra_type_from_id() {
        let t = extra_type_from_id(1).unwrap();
        assert_eq!(t.type_name, "uint8");
        assert_eq!(t.size, 1);
        assert_eq!(t.num_elements, 1);

        let t = extra_type_from_id(10).unwrap();
        assert_eq!(t.type_name, "double");
        assert_eq!(t.size, 8);
    }

    #[test]
    fn test_extra_bytes_record_name() {
        let mut record = ExtraBytesRecord {
            reserved: [0; 2],
            data_type: 1,
            options: 0,
            name: [0; 32],
            unused: [0; 4],
            no_data: [0; 3],
            min: [0; 3],
            max: [0; 3],
            scale: [1.0; 3],
            offset: [0.0; 3],
            description: [0; 32],
        };

        // 设置名称
        let name = b"test_field";
        record.name[..name.len()].copy_from_slice(name);
        assert_eq!(record.name_str(), "test_field");
    }
}
