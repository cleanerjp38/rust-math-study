use std::collections::HashMap;

fn hashmap_4() {
    let sales = [
        ("食品", 1200),
        ("家電", 5000),
        ("食品", 800),
        ("衣類", 3000),
        ("家電", 2000),
        ("食品", 1500),
        ("衣類", 1000),
    ];

    let mut summary: HashMap<String, (u32, u32)> = HashMap::new();

    for (name, value) in sales {
        let entry: &mut (u32, u32) = summary.entry(name.to_string()).or_insert((0, 0));

        entry.0 += 1;
        entry.1 += value;
    }

    for (name, (counts, total)) in summary {
        println!("{}: 合計{}円, {}件, 平均{:.2}円", name, total, counts, total as f64 / counts as f64);
    }

}

fn hashmap_5() {
    let records = [
        ("30-39", "男性", 1000, 120),
        ("30-39", "女性", 800, 320),
        ("40-49", "男性", 1200, 180),
        ("40-49", "女性", 900, 360),
        ("30-39", "男性", 500, 80),
        ("40-49", "女性", 600, 240),
    ];

    let mut distribution: HashMap<(String, String), (u32, u32)> = HashMap::new();

    for (age, sex, employments, non_regular_workers) in records {
        let entry = distribution.entry((age.to_string(), sex.to_string())).or_insert((0, 0));
        entry.0 += employments;
        entry.1 += non_regular_workers;
    }

    for ((age, sex), (employments, non_regular_workers)) in distribution {
        println!("{} {}: {}人, 非正規{}人, {:.2}%", age, sex, employments, non_regular_workers, non_regular_workers as f64 / employments as f64 * 100.0);
    }
}

fn main() {
    hashmap_4();
    println!();
    hashmap_5();
}
//0296_20261226_素振り