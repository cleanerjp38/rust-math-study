use std::collections::HashMap;

fn dereference_6() {
    let mut scores: Vec<u32> = vec![10, 20, 30, 40, 50];
    let entry: &mut u32 = &mut scores[2];
    *entry += 100;
    *entry *= 2;

    println!("{entry}");
    println!("{:?}", scores);
}

fn dereference_7() {
    let mut scores: Vec<u32> = vec![10, 20, 30, 40, 50];

    let mut sum: u32 = 0;

    for x in scores.iter() {
        sum += x;
    }
    println!("{sum}");

    for x in scores.iter_mut() {
        *x *= 2;
    }
    println!("{:?}", scores);

    let sum_2: u32 = scores.iter().sum();
    println!("{sum_2}");
}

fn hashmap_3() {
    let mut inventory: HashMap<&str, u32> = HashMap::from([
        ("りんご", 10),
        ("みかん", 20),
        ("バナナ", 30),
    ]);

    let arrivals = [
        ("りんご", 5),
        ("みかん", 10),
        ("りんご", 3),
        ("ぶどう", 8),
    ];

    for (item, count) in arrivals {
        *inventory.entry(item).or_insert(0) += count;
    }
    println!("{:?}", inventory);

    for x in inventory.values_mut() {
        *x *= 2;
    }
    println!("{:?}", inventory);
}

fn main() {
    dereference_6();
    println!();
    dereference_7();
    println!();
    hashmap_3();
}
//0295_20261225_素振り