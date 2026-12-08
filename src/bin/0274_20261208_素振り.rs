fn suburi_10() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let query: [(usize, usize); 8] = [
        (5, 4),
        (0, 1),
        (0, 2),
        (7, 8),
        (7, 9),
        (8, 1),
        (3, 5),
        (7, 1),
    ];

    for (j, k) in query {
        if n < k || j + 1 < k || n <= j {//この3つの条件式は、1つ削れれるらしい
            println!("No");
            continue;
        }

        let l = j + 1 - k;

        let ans_vec = &a[l..=j];
        println!("{:?}", ans_vec);
    }
}

fn suburi_11() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let query: Vec<(usize, usize)> = vec![
        (3, 6),
        (0, 0),
        (0, 7),
        (7, 0),
        (1, 8),
        (8, 1),
        (4, 5),
        (5, 4),
        (1, 1),
        (8, 8),
        (5, 9),
    ];

    for (l, r) in query {
        if l == 0 || r < l || n < r {
            println!("No");
            continue;
        }

        let ans_vec = &a[l -1..=r - 1];
        println!("{:?}", ans_vec);
    }
}

fn suburi_12() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let query: Vec<(usize, usize, usize)> = vec![
        (3, 7, 3),
        (0, 1, 1),
        (2, 1, 1),
        (1, 1, 1),
        (7, 8, 1),
        (8, 8, 1),
        (1, 9, 8),
        (1, 8, 9),
        (1, 2, 3),
    ];

    for (l, r, k) in query {
        if l == 0 || r < l || n < r {
            println!("No");
            continue;
        }

        if n < k || r + 1 - l < k {
            println!("No");
            continue;
        }

        let count = r + 1 - l - k + 1;
        println!("{count}");

        for i in 0..count {
            let l_0 = l - 1 + i;
            let r_0 = l_0 + k - 1;
            let ans_vec = &a[l_0..=r_0];

            println!("{} {} {:?}", l_0, r_0, ans_vec);
        } 
    }
}

fn main() {
    suburi_10();
    println!("");
    suburi_11();
    println!("");
    suburi_12();
}
//0274_20261208_素振り