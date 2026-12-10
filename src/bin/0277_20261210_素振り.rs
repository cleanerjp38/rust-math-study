fn suburi_1() {
    let a: [u64; 5] = [3, 7, 12, 15, 19];
    let n = a.len();

    let mut sum = 0;
    let mut prefix: Vec<u64> = Vec::with_capacity(n + 1);

    prefix.push(sum);

    for i in 0..n {
        sum += a[i];
        prefix.push(sum);
    }

    println!("{:?}", prefix);
}

fn suburi_2() {
    let a: [u64; 5] = [3, 7, 12, 15, 19];
    let n = a.len();

    let query: [(usize, usize); 8] = [
        (1, 4),
        (0, 5),
        (0, 1),
        (4, 5),
        (2, 4),
        (3, 3),
        (0, 0),
        (5, 5),
    ];

    // 累積和配列を作成する
    let mut sum = 0;
    let mut prefix: Vec<u64> = Vec::new();
    prefix.push(sum);
    
    for i in 0..n {
        sum += a[i];
        prefix.push(sum);
    }

    // 各クエリの答えを出力する
    for (l, r) in query {
        let ans = prefix[r] - prefix[l];
        println!("{ans}");
    }
}

fn main() {
    suburi_1();
    println!("");
    suburi_2();
}
//0277_20261210_素振り