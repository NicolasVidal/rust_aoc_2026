mod d1;

const D1_INPUT: &str = include_str!("../days/d1/p1.txt");
const D1_P1: usize = d1::p1(D1_INPUT);
const D1_P2: usize = d1::p2(D1_INPUT);

fn main() {
    println!("{D1_P1}");
    println!("{D1_P2}");
}
