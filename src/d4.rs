pub const fn p1(s: &str) -> usize {
    p1_bytes(s.as_bytes(), false)
}

pub const fn handle_pattern(pattern: &[u8], pattern_length: usize) -> usize {
    #[allow(clippy::large_stack_arrays)]
    let mut buff = [b'.'; 40_000];
    let mut i = 1;
    'i: while i <= pattern_length {
        let mut buff_pos = 0;
        let mut j = 0;
        while j < pattern_length {
            let new = pattern[j];
            if j < i {
                buff[buff_pos] = new;
                buff_pos += 1;
            } else {
                let idx = j % i;
                let old = buff[idx];
                match (old, new) {
                    (b'?', _) => buff[idx] = new,
                    (_, b'?') => {}
                    (o, n) if o == n => {}
                    _ => {
                        i += 1;
                        continue 'i;
                    }
                }
            }
            j += 1;
        }
        return i;
    }
    panic!("Not Found !");
}

pub const fn p1_bytes(bytes: &[u8], skip_new_lines: bool) -> usize {
    let mut i = 0;

    #[allow(clippy::large_stack_arrays)]
    let mut pattern = [b'.'; 40_000];
    let mut pattern_pos = 0;
    let mut total = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if (c == b'\r' || c == b'\n') && !skip_new_lines {
            if pattern_pos > 0 {
                total += handle_pattern(&pattern, pattern_pos);
            }
            pattern_pos = 0;
        } else if c != b'\r' && c != b'\n' {
            pattern[pattern_pos] = bytes[i];
            pattern_pos += 1;
        }

        i += 1;
    }
    if pattern_pos > 0 {
        total += handle_pattern(&pattern, pattern_pos);
    }
    total
}

pub const fn p2(s: &'static str) -> usize {
    p1_bytes(s.as_bytes(), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_p1_7() {
        assert_eq!(8119, p1(include_str!("../days/d4/p1.txt")))
    }

    #[test]
    pub fn test_p2_7() {
        assert_eq!(1610, p2(include_str!("../days/d4/p1.txt")))
    }

    #[test]
    pub fn test_p1_10() {
        assert_eq!(1, p1("??b?????"))
    }

    #[test]
    pub fn test_p1() {
        assert_eq!(5, p1("o??v???y"))
    }

    #[test]
    pub fn test_p1_2() {
        assert_eq!(4, p1("??bg?v??"))
    }

    #[test]
    pub fn test_p1_22() {
        assert_eq!(2, p1("vb?"))
    }

    #[test]
    pub fn test_p1_3() {
        assert_eq!(1, p1("??b?????"))
    }

    #[test]
    pub fn test_p1_4() {
        assert_eq!(1, p1("???"))
    }

    #[test]
    pub fn test_p1_44() {
        assert_eq!(2, p1("bg"))
    }
}
