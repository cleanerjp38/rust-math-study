use std::collections::HashMap;

fn hashmap_1() {
    let sales = [
        ("食品", 1200),
        ("家電", 5000),
        ("食品", 800),
        ("衣類", 3000),
        ("家電", 2000),
        ("食品", 1500),
        ("衣類", 1000),
    ];

    let mut map = HashMap::new();

    for (goods, value) in sales {
        *map.entry(goods).or_insert(0) += value;
    }

    for (goods, value) in map {
        println!("{}: {}", goods, value);
    }
}

fn hashmap_2() {
    let sales = [
    ("食品", 1200),
    ("家電", 5000),
    ("食品", 800),
    ("衣類", 3000),
    ("家電", 2000),
    ("食品", 1500),
    ("衣類", 1000),
];

    let mut category_stats: HashMap<&str, (u32, i32)> = HashMap::new();

    for (goods, value) in sales {
        let entry = category_stats.entry(goods).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += value;
    }

    for (goods, (count, value)) in category_stats {
        println!("{}: 合計{}円, {}件, 平均{}円", goods, value, count, value as f64 / count as f64);
    }
}

fn dereference_1() {
    let a: u32 = 100;

    let b: &u32 = &a;
    println!("{b}");
    println!("{}", *b);
    println!("{a}");
}

fn dereference_2() {
    let mut a: u32 = 100;

    let b: &mut u32 = &mut a;
    *b += 50;
    *b *= 2;
    println!("{b}");
    println!("{a}");
}

fn dereference_3() {
    let mut a: u32 = 100;

    let b : &mut u32 = &mut a;
    let mut c: u32 = *b;
    c += 50;
    *b += 200;

    println!("{b}");
    println!("{c}");
    println!("{a}");
    //a -> b -> cの順では出力できなかった
}

fn dereference_4() {
    let mut data: (u32, u32) = (10, 20);

    let entry: &mut (u32, u32) = &mut data;
    (*entry).0 += 5;
    entry.1 += 10;

    println!("{:?}", entry);
    println!("{:?}", data);
}

fn dereference_5() {
    let mut score: u32 = 100;

    add_score(&mut score, 20);
    println!("{score}");

    add_score(&mut score, 30);
    println!("{score}");

    add_score(&mut score, 50);
    println!("{score}");
}

fn add_score(score: &mut u32, add: u32) {
        *score += add;
}

fn main() {
    hashmap_1();
    println!();
    hashmap_2();
    println!();
    dereference_1();
    println!();
    dereference_2();
    println!();
    dereference_3();
    println!();
    dereference_4();
    println!();
    dereference_5();
}
//0294_20261224_素振り