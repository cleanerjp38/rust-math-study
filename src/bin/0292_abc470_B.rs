use proconio::input;
use std::collections::HashMap;

fn main() {
    input! {
        n: usize,
        c: [u32; n],
    }

    let mut map = HashMap::new();

    for a in c {
        *map.entry(a).or_insert(0) += 1;
    }

    let max = map.values().max().unwrap();

    let ans = n - max;

    println!("{ans}");
}
//0292_abc470_B