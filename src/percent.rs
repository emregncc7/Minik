/// Returns ASCII bytes (left-aligned, space-padded to 4 bytes) and the used length.
///
/// Examples:
///   Some(8)   -> (b"8%  ", 2)
///   Some(31)  -> (b"31% ", 3)
///   Some(100) -> (b"100%", 4)
///   None      -> (b"--  ", 2)
///
/// Values above 100 are clamped to 100.
pub fn label(value: Option<u8>) -> ([u8; 4], i32) {
    match value {
        None => {
            let mut buf = [b' '; 4];
            buf[0] = b'-';
            buf[1] = b'-';
            (buf, 2)
        }
        Some(v) => {
            let v = if v > 100 { 100 } else { v };
            let mut buf = [b' '; 4];
            if v == 100 {
                buf[0] = b'1';
                buf[1] = b'0';
                buf[2] = b'0';
                buf[3] = b'%';
                (buf, 4)
            } else if v >= 10 {
                let tens = v / 10;
                let ones = v % 10;
                buf[0] = b'0' + tens;
                buf[1] = b'0' + ones;
                buf[2] = b'%';
                (buf, 3)
            } else {
                buf[0] = b'0' + v;
                buf[1] = b'%';
                (buf, 2)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        let (buf, len) = label(Some(0));
        assert_eq!(len, 2);
        assert_eq!(&buf[..len as usize], b"0%");
    }

    #[test]
    fn test_single_digit() {
        let (buf, len) = label(Some(8));
        assert_eq!(len, 2);
        assert_eq!(&buf[..len as usize], b"8%");
    }

    #[test]
    fn test_two_digits() {
        let (buf, len) = label(Some(31));
        assert_eq!(len, 3);
        assert_eq!(&buf[..len as usize], b"31%");
    }

    #[test]
    fn test_hundred() {
        let (buf, len) = label(Some(100));
        assert_eq!(len, 4);
        assert_eq!(&buf[..len as usize], b"100%");
    }

    #[test]
    fn test_none() {
        let (buf, len) = label(None);
        assert_eq!(len, 2);
        assert_eq!(&buf[..len as usize], b"--");
    }

    #[test]
    fn test_clamp_above_100() {
        let (buf, len) = label(Some(255));
        assert_eq!(len, 4);
        assert_eq!(&buf[..len as usize], b"100%");
    }

    #[test]
    fn test_boundary_99() {
        let (buf, len) = label(Some(99));
        assert_eq!(len, 3);
        assert_eq!(&buf[..len as usize], b"99%");
    }

    #[test]
    fn test_boundary_10() {
        let (buf, len) = label(Some(10));
        assert_eq!(len, 3);
        assert_eq!(&buf[..len as usize], b"10%");
    }

    #[test]
    fn test_boundary_9() {
        let (buf, len) = label(Some(9));
        assert_eq!(len, 2);
        assert_eq!(&buf[..len as usize], b"9%");
    }

    #[test]
    fn test_padding_bytes_are_spaces() {
        let (buf, len) = label(Some(5));
        assert_eq!(len, 2);
        assert_eq!(buf[2], b' ');
        assert_eq!(buf[3], b' ');
    }
}
