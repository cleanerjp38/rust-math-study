use proconio::input;
use std::{cmp::Reverse, collections::BinaryHeap};

fn main() {
    input! {
        n: usize,
        a: [u64; n],
    }

    let mut heap =BinaryHeap::with_capacity(3);

    for &num in a.iter().take(3) {
        heap.push(Reverse(num));
    }

    let mut min = heap.peek().unwrap().0;
    println!("{min}");

    for &num in a.iter().skip(3) {
        if num > min {
            heap.pop().unwrap().0;
            heap.push(Reverse(num));
        }

        min = heap.peek().unwrap().0;
        println!("{min}");
    }
}
//0275_abc476_C_2回目