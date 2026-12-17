use proconio::input;
use std::collections::HashMap;

fn main() {
    input! {
        n: usize,
        k: usize,
        a: [u64; n],
    }

    let mut map = HashMap::with_capacity(k);

    for class in a {
        *map.entry(class).or_insert(0) += 1;
    }

    let max_students = map.values().max().unwrap();
    let mut count = 0;

    for (_class, students) in &map {
    //for students in map.values() { でも同じ
        if students + 1 >= *max_students {
            count += 1;
        }
    }

    println!("{count}");
}
//0285_abc473_C