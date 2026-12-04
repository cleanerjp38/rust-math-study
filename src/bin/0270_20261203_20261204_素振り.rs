fn suburi_1() {
    let x = 40;
    let a = [3, 7, 12, 15, 19, 19, 23, 28, 35];
    let n = a.len();

    let a_1 = a.partition_point(|&v| v < x);
    let a_2 = a.partition_point(|&v| v <= x);

    if a_1 >= n {
        println!("-1");
    } else {
        println!("{}", a[a_1]);
    }

    if a_2 >= n {
        println!("-1");
    } else {
        println!("{}", a[a_2]);
    }

    if a_2 == 0 {
        println!("-1");
    } else {
        println!("{}", a[a_2 - 1]);
    }

    if a_1 == 0 {
        println!("-1");
    } else {
        println!("{}", a[a_1 - 1]);
    }
}

fn suburi_2() {
    let _q = 8;
    let a = [3, 7, 12, 15, 19, 19, 23, 28, 35];
    let n = a.len();
    let querry = [
        (10, 16),
        (20, 22),
        (19, 19),
        (1, 2),
        (1, 3),
        (30, 40),
        (35, 35),
        (36, 40)
    ];

    for (l, r) in querry {
        let a_l = a.partition_point(|&v| v < l);
        let a_r = a.partition_point(|&v| v <= r) ;

        if a_l >= n || a_r == 0 {
            println!("No");
            continue;
        }

        if a_r - 1 >= a_l {
            println!("Yes");
        } else {
            println!("No");
        }

        // なんと、この書き方でいいのか
        // if a_r >= a_l + 1 {
        //     println!("Yes");
        // } else {
        //     println!("No");
        // }
    }
}

fn suburi_3() {
    let a = [3, 7, 12, 15, 19, 19, 23, 28, 35];
    let n = a.len();
    let query = [
        (10, 16),
        (20, 22),
        (19, 19),
        (1, 2),
        (1, 3),
        (30, 40),
        (35, 35),
        (36, 40),
        (1, 40),
        (12, 23),
    ];

    for (l, r) in query {
        let a_l = a.partition_point(|&v| v < l);
        let a_r = a.partition_point(|&v| v <= r);

        let ans = a_r - a_l;

        println!("{ans}");
    } 
}
// 二分探索は半開区間を使うとやりやすいのか？
// a_rは開区間、a_lは閉区間なので、a_r - a_lでl <= x <= rが成立する？


fn main() {
    suburi_1();
    suburi_2();
    suburi_3();
}
//0270_20261203_20261204_素振り