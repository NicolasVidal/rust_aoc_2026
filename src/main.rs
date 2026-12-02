mod d1;
mod d2;

const D1_INPUT: &str = include_str!("../days/d1/p1.txt");
const D1_P1: usize = d1::p1(D1_INPUT);
const D1_P2: usize = d1::p2(D1_INPUT);

const D2_INPUT: &str = include_str!("../days/d2/p1.txt");
const D2_P1: usize = d2::p1(D2_INPUT);
const D2_P2: usize = d2::p2(D2_INPUT);

fn main() {
    println!("D1 P1 {D1_P1}");
    println!("D1 P2 {D1_P2}");
    println!("D2 P1 {D2_P1}");
    println!("D2 P2 {D2_P2}");
}
