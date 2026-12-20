pub fn label(rate: Option<u64>) -> ([u8; 12], i32) {
    let mut bytes = [0; 12];
    let Some(rate) = rate else {
        bytes[..2].copy_from_slice(b"--");
        return (bytes, 2);
    };

    let (scale, suffix): (u64, &[u8]) = match rate {
        0..=999 => (1, b" B/s"),
        1_000..=999_999 => (1_000, b" KB/s"),
        1_000_000..=999_999_999 => (1_000_000, b" MB/s"),
        _ => (1_000_000_000, b" GB/s"),
    };
    let whole = (rate / scale).min(999);
    let mut len = 0;

    if whole >= 100 {
        bytes[len] = b'0' + (whole / 100) as u8;
        len += 1;
    }
    if whole >= 10 {
        bytes[len] = b'0' + (whole / 10 % 10) as u8;
        len += 1;
    }
    bytes[len] = b'0' + (whole % 10) as u8;
    len += 1;

    if scale > 1 && whole < 10 {
        bytes[len] = b'.';
        bytes[len + 1] = b'0' + (rate % scale / (scale / 10)) as u8;
        len += 2;
    }

    bytes[len..len + suffix.len()].copy_from_slice(suffix);
    (bytes, (len + suffix.len()) as i32)
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn formats_boundaries() {
        let cases: &[(Option<u64>, &[u8])] = &[
            (None, b"--"),
            (Some(0), b"0 B/s"),
            (Some(999), b"999 B/s"),
            (Some(1_000), b"1.0 KB/s"),
            (Some(9_999), b"9.9 KB/s"),
            (Some(10_000), b"10 KB/s"),
            (Some(789_999), b"789 KB/s"),
            (Some(999_999), b"999 KB/s"),
            (Some(1_000_000), b"1.0 MB/s"),
            (Some(1_299_999), b"1.2 MB/s"),
            (Some(999_999_999), b"999 MB/s"),
            (Some(1_000_000_000), b"1.0 GB/s"),
            (Some(998_999_999_999), b"998 GB/s"),
            (Some(999_000_000_000), b"999 GB/s"),
            (Some(1_000_000_000_000), b"999 GB/s"),
            (Some(u64::MAX), b"999 GB/s"),
        ];

        for &(rate, expected) in cases {
            let (bytes, len) = label(rate);
            assert_eq!(len, expected.len() as i32, "rate {rate:?}");
            assert_eq!(&bytes[..len as usize], expected, "rate {rate:?}");
        }
    }
}
