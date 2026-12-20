/// Kitty, bunny, and bear faces in metric order.
pub const PETS: [[&[u8; 11]; 11]; 3] = [
    // Kitty
    [
        b".#.......#.",
        b".##.....##.",
        b".#+#...#+#.",
        b".#+#####+#.",
        b".#+++++++#.",
        b"#++#+++#++#",
        b"#*+++#+++*#",
        b"#++++#++++#",
        b".#+++++++#.",
        b"..#######..",
        b"...........",
    ],
    // Bunny
    [
        b"..##...##..",
        b"..#+#.#+#..",
        b"..#+#.#+#..",
        b"..#+#.#+#..",
        b"..#+++++#..",
        b".#+++++++#.",
        b".#++#+#++#.",
        b"#*+++#+++*#",
        b"#+++++++++#",
        b".#+++++++#.",
        b"..#######..",
    ],
    // Bear
    [
        b".##.....##.",
        b"#++#...#++#",
        b"#+#######+#",
        b".##+++++##.",
        b".#+++++++#.",
        b"#++#+++#++#",
        b"#*++###++*#",
        b"#++++#++++#",
        b".#+++++++#.",
        b"..#######..",
        b"...........",
    ],
];

#[cfg(test)]
mod tests {
    use super::PETS;

    #[test]
    fn rows_use_valid_pixels_and_are_symmetric() {
        assert_eq!(PETS.len(), 3);
        for pet in &PETS {
            assert_eq!(pet.len(), 11);
            for row in pet {
                assert_eq!(row.len(), 11);
                assert!(row.iter().all(|&pixel| matches!(pixel, b'.' | b'#' | b'+' | b'*')));
                assert!(row.iter().eq(row.iter().rev()));
            }
        }
    }
}
