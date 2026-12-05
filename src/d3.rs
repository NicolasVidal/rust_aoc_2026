pub const fn p1(s: &str) -> usize {
    p1_bytes(s.as_bytes())
}

const fn col_count(bytes: &[u8]) -> usize {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' || bytes[i] == b'\n' {
            break;
        }
        i += 1;
    }
    i
}

pub const fn p1_bytes(bytes: &[u8]) -> usize {
    let col_count = col_count(bytes);
    #[allow(clippy::large_stack_arrays)]
    let mut buffer = [b'.'; 32768];

    let mut i = 0;
    let mut buffer_index = 0;
    while i < bytes.len() {
        if bytes[i] != b'\r' && bytes[i] != b'\n' {
            buffer[buffer_index] = bytes[i];
            buffer_index += 1;
        }
        i += 1;
    }

    let mut total = 0;

    let row_count = buffer_index / col_count;
    let mut i = 0;
    while i < row_count * col_count {
        let c = buffer[i];

        if c == b'#' {
            let start_row = i / col_count;
            let start_col = i % col_count;

            let mut col = start_col + 1;

            while col < col_count {
                let c2 = buffer[start_row * col_count + col];
                if c2 == b'#' {
                    let diff = col - start_col;
                    if start_row + diff < row_count
                        && buffer[(start_row + diff) * col_count + start_col] == b'#'
                        && buffer[(start_row + diff) * col_count + col] == b'#'
                    {
                        total += 1;
                    }
                }

                col += 1;
            }
        }

        i += 1;
    }

    total
}

#[allow(unused)]
pub const fn p2(s: &'static str) -> usize {
    let bytes = s.as_bytes();
    let col_count = col_count(bytes);
    #[allow(clippy::large_stack_arrays)]
    let mut buffer = [b'.'; 32768];

    let mut i = 0;
    let mut buffer_index = 0;
    while i < bytes.len() {
        if bytes[i] != b'\r' && bytes[i] != b'\n' {
            buffer[buffer_index] = bytes[i];
            buffer_index += 1;
        }
        i += 1;
    }

    let mut total = 0;
    #[allow(clippy::cast_possible_truncation)]
    #[allow(clippy::cast_possible_wrap)]
    let row_count = (buffer_index / col_count) as i32;
    #[allow(clippy::cast_possible_truncation)]
    #[allow(clippy::cast_possible_wrap)]
    let col_count = col_count as i32;

    let mut i = 0;
    while i < row_count * col_count {
        #[allow(clippy::cast_possible_truncation)]
        #[allow(clippy::cast_sign_loss)]
        let c = buffer[i as usize];

        if c == b'#' {
            let start_row = i / col_count;
            let start_col = i % col_count;

            let mut j = i + 1;

            #[allow(long_running_const_eval)]
            while j < row_count * col_count {
                #[allow(clippy::cast_possible_truncation)]
                #[allow(clippy::cast_sign_loss)]
                let c2 = buffer[j as usize];
                if c2 == b'#' {
                    let col = j % col_count;
                    let row = j / row_count;
                    let col_diff = col - start_row;
                    let row_diff = row - start_col;

                    let row_1 = row + col_diff;
                    let col_1 = col - row_diff;

                    let row_2 = row_1 - row_diff;
                    let col_2 = col_1 - col_diff;

                    #[allow(clippy::cast_possible_truncation)]
                    #[allow(clippy::cast_sign_loss)]
                    if row_1 >= 0
                        && col_1 >= 0
                        && row_2 >= 0
                        && col_2 >= 0
                        && row_1 < row_count
                        && col_1 < col_count
                        && row_2 < row_count
                        && col_2 < col_count
                        && buffer[(row_1 * col_count + col_1) as usize] == b'#'
                        && buffer[(row_2 * col_count + col_2) as usize] == b'#'
                        && i <= row_1 * col_count + col_1
                        && i <= row_2 * col_count + col_2
                    {
                        total += 1;
                    }
                }

                j += 1;
            }
        }

        i += 1;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_p1_7() {
        assert_eq!(273, p1(include_str!("../days/d3/p1.txt")))
    }

    #[test]
    pub fn test_p1() {
        assert_eq!(
            2,
            p1("#..#
.##.
.##.
#..#")
        )
    }

    #[test]
    pub fn test_p1_2() {
        assert_eq!(
            2,
            p1("#...#
.....
..#.#
.....
#.#.#")
        )
    }

    #[test]
    pub fn test_p1_3() {
        assert_eq!(
            2,
            p1("#...#..
.......
..#...#
.......
#...#..
.......
..#...#")
        )
    }

    #[test]
    pub fn test_p1_4() {
        assert_eq!(
            2,
            p1(".##..
.##.#
.....
#.##.
..##.")
        )
    }

    #[test]
    pub fn test_p1_5() {
        assert_eq!(
            5,
            p1("#.#.#
.....
#.#.#
.....
#.#.#")
        )
    }

    #[test]
    pub fn test_p1_6() {
        assert_eq!(
            30,
            p1("#####
#####
#####
#####
#####")
        )
    }

    #[test]
    pub fn test_p2_7() {
        assert_eq!(972, p2(include_str!("../days/d3/p1.txt")))
    }
    #[test]
    pub fn test_p2() {
        assert_eq!(
            1,
            p2("#...#
.....
.....
.....
#...#")
        )
    }

    #[test]
    pub fn test_p2_2() {
        assert_eq!(
            1,
            p2(".#...
....#
.....
#....
...#.")
        )
    }

    #[test]
    pub fn test_p2_3() {
        assert_eq!(
            1,
            p2("....#..
.......
#......
.......
......#
.......
..#....")
        )
    }

    #[test]
    pub fn test_p2_4() {
        assert_eq!(
            6,
            p2("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#")
        )
    }

    #[test]
    pub fn test_p2_5() {
        assert_eq!(
            6,
            p2("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..")
        )
    }

    #[test]
    pub fn test_p2_6() {
        assert_eq!(
            5,
            p2("#.###
.##.#
##.##
.#.#.
.##.#")
        )
    }

    #[test]
    pub fn test_p2_8() {
        assert_eq!(
            196,
            p2("#######
#######
#######
#######
#######
#######
#######")
        )
    }
}
