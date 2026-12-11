fn suburi_3() {
    let a: [u64; 5] = [3, 7, 12, 15, 19];
    let n = a.len();

    let query: [(usize, usize); 8] = [
        (2, 4),
        (1, 5),
        (1, 1),
        (5, 5),
        (3, 4),
        (2, 2),
        (1, 4),
        (2, 5),
    ];

    // 累積和配列を作成する
    let mut prefix = Vec::new();
    let mut sum = 0;
    prefix.push(sum);

    for i in 0..n {
        sum += a[i];
        prefix.push(sum);
    }

    for (l, r) in query {
        let ans = prefix[r] - prefix[l - 1];
        println!("{ans}");
    }

    // 各クエリの答えを出力する
}

fn suburi_4() {
    let a: [u64; 8] = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let query: Vec<(usize, usize, u64)> = vec![
        (3, 6, 60),
        (3, 6, 69),
        (3, 6, 70),
        (1, 8, 142),
        (1, 8, 143),
        (1, 1, 3),
        (8, 8, 36),
        (0, 3, 10),
        (0, 0, 10),
        (5, 3, 10),
        (3, 9, 10),
        (9, 9 ,10),
        // 必要に応じてテストケースを追加する
    ];

    let mut prefix = Vec::with_capacity(n + 1);
    let mut sum = 0;
    prefix.push(sum);

    for i in 0..n {
        sum += a[i];
        prefix.push(sum);
    }

    for (l, r, x) in query {
        if n < r || l == 0 || r < l {
            println!("Invalid");
            continue;
        }

        let l_r_sum = prefix[r] - prefix[l - 1];

        if x <= l_r_sum {
            println!("Yes");
        } else {
            println!("No");
        }
    }
}

fn suburi_5() {
    let a: [u64; 8] = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let l: usize = 2;

    let mut sum = 0;

    for r in l..n {
        let count = r + 1 - l;
        sum += a[r];

        println!("{} {} {} {}", l, r, count, sum);        
    }

    // let mut prefix = Vec::new();
    // let mut sum = 0;
    // prefix.push(sum);

    // for i in 0..l {
    //     sum += a[i];
    //     prefix.push(sum);
    // }

    // for r in l..n {
    //     let count = r + 1 - l; 
    //     sum += a[r];
    //     prefix.push(sum);
    //     let range_sum = prefix[r + 1] - prefix[l];

    //     println!("{} {} {} {}", l, r, count, range_sum);
    // }
}

fn main() {
    suburi_3();
    println!();
    suburi_4();
    println!();
    suburi_5();
}
//0278_20261211_素振り