/// Disk mascots in renderer order: SSD chick (pastel yellow), HDD frog (mint green).
/// `.` is transparent, `#` is dark, `+` is the body color, and `*` is pink blush.
pub const FRIENDS: [[&[u8;11];11];2] = [
    [
        b"...........",
        b"...#####...",
        b"..#+++++#..",
        b".#+++++++#.",
        b".#++#+#++#.",
        b".#*++#++*#.",
        b".#++###++#.",
        b".#+++++++#.",
        b"..#+++++#..",
        b"...#####...",
        b"...........",
    ],
    [
        b"...........",
        b".###...###.",
        b"#+++#.#+++#",
        b"#+#++#++#+#",
        b"#+++++++++#",
        b".#*+++++*#.",
        b".#++###++#.",
        b".#+++++++#.",
        b"..#+++++#..",
        b"...#####...",
        b"...........",
    ],
];

#[cfg(test)]
mod tests {
    use super::FRIENDS;

    #[test]
    fn friends_use_the_palette_and_are_symmetric() {
        assert_ne!(FRIENDS[0], FRIENDS[1]);
        for face in &FRIENDS {
            for pixel in b".#+*" {
                assert!(face.iter().any(|row| row.contains(pixel)));
            }
            for row in face {
                assert!(row.iter().all(|pixel| b".#+*".contains(pixel)));
                assert!(row.iter().eq(row.iter().rev()));
            }
        }
    }
}
