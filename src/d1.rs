pub const fn parse_number(s: &'static str, start: usize, end: usize) -> u32 {
    let mut total = 0;
    let bytes = s.as_bytes();
    let mut i = start;
    while i < end {
        let c = bytes[i];
        total = total * 10 + (c - b'0') as u32;
        i += 1;
    }

    total
}

pub const fn parse_lines(s: &'static str) -> [u32; 1000] {
    let mut i = 0;
    let mut start = 0;
    let bytes = s.as_bytes();
    let mut counts = [0; 1000];
    while i < s.len() {
        let c = bytes[i];
        match c {
            b'\n' | b'\r' => {
                if start < i {
                    let num = parse_number(s, start, i) as usize;
                    counts[num] += 1;
                }
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    counts
}

const fn get_best_three(counts: &[u32]) -> (usize, usize, usize) {
    let mut i = 0usize;
    let mut first = (0, 0);
    let mut second = (0, 0);
    let mut third = (0, 0);

    while i < counts.len() {
        let count = counts[i];
        if first.1 < count {
            third = second;
            second = first;
            first = (i, count);
        } else if second.1 < count {
            third = second;
            second = (i, count);
        } else if third.1 < count {
            third = (i, count);
        }

        i += 1;
    }
    (first.0, second.0, third.0)
}

const fn get_worse_three(counts: &[u32]) -> (usize, usize, usize) {
    let mut i = 0usize;
    let mut first = (0, u32::MAX);
    let mut second = (0, u32::MAX);
    let mut third = (0, u32::MAX);

    while i < counts.len() {
        let count = counts[i];
        if count == 0 {
        } else if first.1 > count {
            third = second;
            second = first;
            first = (i, count);
        } else if second.1 > count {
            third = second;
            second = (i, count);
        } else if third.1 > count {
            third = (i, count);
        }

        i += 1;
    }
    (first.0, second.0, third.0)
}

pub const fn p1(s: &'static str) -> usize {
    let counts = parse_lines(s);
    let (f, s, t) = get_best_three(&counts);
    f * s * t
}

pub const fn p2(s: &'static str) -> usize {
    let counts = parse_lines(s);
    let (f, s, t) = get_worse_three(&counts);
    f * s * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_p1() {
        println!("{}", p1(include_str!("../days/d1/p1_test.txt")))
    }

    #[test]
    pub fn test_p2() {
        println!("{}", p2(include_str!("../days/d1/p1_test.txt")))
    }
}
