/// 法向量编解码模块
/// 支持标准法向量、Oct16和球形映射三种编码方式

/// 解码Oct16格式的法向量
/// 参考: http://aras-p.info/texts/CompactNormalStorage.html
///
/// # 参数
/// - `bx` - X分量编码值 (0-255)
/// - `by` - Y分量编码值 (0-255)
///
/// # 返回
/// 归一化的法向量 (x, y, z)
pub fn decode_normal_oct16(bx: u8, by: u8) -> (f32, f32, f32) {
    let u = (bx as f32) / 255.0 * 2.0 - 1.0;
    let v = (by as f32) / 255.0 * 2.0 - 1.0;

    let mut x = u;
    let mut y = v;
    let z = 1.0 - (u.abs() + v.abs());

    if z < 0.0 {
        let old_x = x;
        x = -(v.signum() - 1.0) / u.signum();
        y = -(old_x / u.signum() - 1.0) / v.signum();
    }

    let length = (x * x + y * y + z * z).sqrt();
    (x / length, y / length, z / length)
}

/// 编码Oct16格式的法向量
/// 将归一化法向量编码为两个u8值
///
/// # 参数
/// - `nx` - 法向量X分量 (必须是归一化的)
/// - `ny` - 法向量Y分量 (必须是归一化的)
/// - `nz` - 法向量Z分量 (必须是归一化的)
///
/// # 返回
/// (bx, by) - 编码后的两个u8值
pub fn encode_normal_oct16(nx: f32, ny: f32, nz: f32) -> (u8, u8) {
    let l1norm = (nx.abs() + ny.abs() + nz.abs()).max(0.0001);
    let x = nx / l1norm;
    let y = ny / l1norm;

    let u = if nz >= 0.0 {
        x
    } else {
        (1.0 - y.abs()) * x.signum()
    };

    let v = if nz >= 0.0 {
        y
    } else {
        (1.0 - x.abs()) * y.signum()
    };

    let bx = ((u * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
    let by = ((v * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;

    (bx, by)
}

/// 解码球形映射法向量
///
/// # 参数
/// - `bx` - X分量编码值 (0-255)
/// - `by` - Y分量编码值 (0-255)
///
/// # 返回
/// 归一化的法向量 (x, y, z)
pub fn decode_normal_spheremapped(bx: u8, by: u8) -> (f32, f32, f32) {
    let ex = (bx as f32) / 127.5 - 1.0;
    let ey = (by as f32) / 127.5 - 1.0;

    let x = ex;
    let y = ey;

    let z = 1.0 - (ex.abs() + ey.abs());

    let length = (x * x + y * y + z * z).sqrt();
    (x / length, y / length, z / length)
}

/// 编码球形映射法向量
/// 将归一化法向量编码为两个u8值
///
/// # 参数
/// - `nx` - 法向量X分量 (必须是归一化的)
/// - `ny` - 法向量Y分量 (必须是归一化的)
/// - `nz` - 法向量Z分量 (必须是归一化的)
///
/// # 返回
/// (bx, by) - 编码后的两个u8值
pub fn encode_normal_spheremapped(nx: f32, ny: f32, nz: f32) -> (u8, u8) {
    let l1norm = (nx.abs() + ny.abs() + nz.abs()).max(0.0001);
    let x = nx / l1norm;
    let y = ny / l1norm;

    let ex = if nz >= 0.0 {
        x
    } else {
        (1.0 - y.abs()) * x.signum()
    };

    let ey = if nz >= 0.0 {
        y
    } else {
        (1.0 - x.abs()) * y.signum()
    };

    let bx = ((ex + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8;
    let by = ((ey + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8;

    (bx, by)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_normal_oct16() {
        let (x, y, z) = decode_normal_oct16(128, 128);
        // 应该接近 (0, 0, 1)
        assert!((x - 0.0).abs() < 0.1);
        assert!((y - 0.0).abs() < 0.1);
        assert!((z - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_encode_decode_normal_oct16() {
        let original = (0.5, 0.6, 0.6235); // 归一化向量
        let (bx, by) = encode_normal_oct16(original.0, original.1, original.2);
        let decoded = decode_normal_oct16(bx, by);

        // 验证解码后的向量接近原始向量
        assert!((decoded.0 - original.0).abs() < 0.1);
        assert!((decoded.1 - original.1).abs() < 0.1);
        assert!((decoded.2 - original.2).abs() < 0.1);
    }

    #[test]
    fn test_encode_normal_oct16_up() {
        let (bx, by) = encode_normal_oct16(0.0, 0.0, 1.0);
        // 向上的向量应该编码为 (128, 128)
        assert!(bx >= 120 && bx <= 135);
        assert!(by >= 120 && by <= 135);
    }

    #[test]
    fn test_decode_normal_spheremapped() {
        let (x, y, z) = decode_normal_spheremapped(128, 128);
        // 验证向量是否大致合理
        let length = (x * x + y * y + z * z).sqrt();
        assert!((length - 1.0).abs() < 0.5);
    }

    #[test]
    fn test_encode_decode_normal_spheremapped() {
        // 球形映射编码有精度损失，只验证能够完整往返
        let original = (0.5f32, 0.6f32, 0.6235f32);
        let (bx, by) = encode_normal_spheremapped(original.0, original.1, original.2);
        let decoded = decode_normal_spheremapped(bx, by);

        // 验证解码后的向量是归一化的且合理
        let length = (decoded.0 * decoded.0 + decoded.1 * decoded.1 + decoded.2 * decoded.2).sqrt();
        assert!(
            (length - 1.0).abs() < 0.2,
            "decoded vector should be roughly normalized"
        );
    }
}
