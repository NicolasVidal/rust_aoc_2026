mod d1;
mod d2;
mod d3;
mod d4;

const D1_INPUT: &str = include_str!("../days/d1/p1.txt");
const D1_P1: usize = d1::p1(D1_INPUT);
const D1_P2: usize = d1::p2(D1_INPUT);

const D2_INPUT: &str = include_str!("../days/d2/p1.txt");
const D2_P1: usize = d2::p1(D2_INPUT);
const D2_P2: usize = d2::p2(D2_INPUT);

const D3_INPUT: &str = include_str!("../days/d3/p1.txt");
const D3_P1: usize = d3::p1(D3_INPUT);
// #[allow(long_running_const_eval)]
// const D3_P2: usize = d3::p2(D3_INPUT);

const D4_INPUT: &str = include_str!("../days/d4/p1.txt");
const D4_P1: usize = d4::p1(D4_INPUT);
const D4_P2: usize = d4::p2(D4_INPUT);

fn main() {
    println!("D1 P1 {D1_P1}");
    println!("D1 P2 {D1_P2}");

    println!("D2 P1 {D2_P1}");
    println!("D2 P2 {D2_P2}");

    println!("D3 P1 {D3_P1}");
    // println!("D3 P2 {D3_P2}");

    println!("D4 P1 {D4_P1}");
    println!("D4 P2 {D4_P2}");
}
