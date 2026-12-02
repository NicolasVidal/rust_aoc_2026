pub const fn p1(s: &str) -> usize {
    p1_bytes(s.as_bytes())
}

pub const fn p1_bytes(bytes: &[u8]) -> usize {
    let mut travel_distance = 0;
    let mut i = 0;
    let sequence = *b"roygbv";
    let mut sequence_pos = 1;
    let mut distance = 1;

    let seq_len = sequence.len();
    let bytes_len = bytes.len();
    while i < bytes_len {
        let c = bytes[i];
        if c == b'\r' || c == b'\n' {
            break;
        }
        let w = sequence[sequence_pos];
        if c == w {
            travel_distance += distance;
            distance = 0;
            i += 1;
        }
        sequence_pos += 1;
        distance += 1;
        if sequence_pos >= seq_len {
            sequence_pos = 0;
        }
    }

    travel_distance
}

const fn index_from_byte(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("WTF"),
    }
}

pub const fn p2(s: &'static str) -> usize {
    let mut i = 0;
    let bytes = s.as_bytes();
    let sequence = *b"roygbv";
    let bytes_len = bytes.len();
    let mut counts = [0, 0, 0, 0, 0, 0];
    while i < bytes_len {
        let c = bytes[i];
        if c == b'\r' || c == b'\n' {
            break;
        }
        counts[index_from_byte(c)] += 1;
        i += 1;
    }

    let mut new_input = [b'\n'; 1024];

    new_input[0] = b'r';
    counts[0] -= 1;
    let mut i = 1;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\r' || c == b'\n' {
            break;
        }
        let prev = new_input[i - 1];
        let mut j = 0;
        while j < 6 {
            let mut index = index_from_byte(prev);
            if index >= j {
                index -= j;
            } else {
                index = 6 - j - index;
            }
            if counts[index] > 0 {
                new_input[i] = sequence[index];
                counts[index] -= 1;
                break;
            }
            j += 1;
        }
        i += 1;
    }

    p1_bytes(&new_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_p1() {
        assert_eq!(11, p1("roygbv"))
    }

    #[test]
    pub fn test_p1_2() {
        assert_eq!(30, p1("vbgyor"))
    }

    #[test]
    pub fn test_p1_3() {
        assert_eq!(35, p1("vvvvvv"))
    }

    #[test]
    pub fn test_p2() {
        assert_eq!(32, p2("rybryb"))
    }

    #[test]
    pub fn test_p2_2() {
        assert_eq!(33, p2("vrvbvg"))
    }

    #[test]
    pub fn test_p2_3() {
        assert_eq!(55, p2("groovyyoyo"))
    }

    #[test]
    pub fn test_p2_4() {
        assert_eq!(103, p2("roygbvroygbvroygbv"))
    }
}
