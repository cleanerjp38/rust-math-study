fn suburi_3() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let l = 3;
    let r = 6;
    let ans_1 = l - 1;// 0-indexedの閉区間の左端
    let ans_2 = r - 1;// 0-indexedの閉区間の右端
    let ans_3 = l - 1;// 0-indexedの半開区間の左端
    let ans_4 = r;// 0-indexedの半開区間の右端
    let ans_5 = a[l - 1];// 区間内の最初の要素の値
    let ans_6 = a[r - 1];// 区間内の最後の要素の値

    println!("{ans_1}");
    println!("{ans_2}");
    println!("{ans_3}");
    println!("{ans_4}");
    println!("{ans_5}");
    println!("{ans_6}");
}

fn suburi_4() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let l = 3;
    let r = 6;

    // let ans_7: u32 = a[l - 1..=r - 1].iter().sum();
    // let ans_8: u32 = a[l - 1..=r - 1].iter().sum();
    // let ans_9: u32 = a[l - 1..r].iter().sum();
    let mut ans_7: u32 = 0;
    for _ in l..=r {
        ans_7 += 1;
    }

    let mut ans_8: u32 = 0;
    for _ in l - 1..=r - 1 {
        ans_8 += 1;
    }

    let mut ans_9: u32 = 0;
        for _ in l - 1..r {
        ans_9 += 1;
    }

    let ans_10 = l - 1;
    let ans_11 = a.len() - r;
    let ans_12 = a.len() + l - 1 - r;

    println!("{ans_7}");
    println!("{ans_8}");
    println!("{ans_9}");
    println!("{ans_10}");
    println!("{ans_11}");
    println!("{ans_12}");
}

fn suburi_4_2() {
    let _a = [3, 7, 12, 15, 19, 23, 28, 35];
    let l = 3;
    let r = 6;


    let ans_7 = r - l + 1/* 1-indexedの閉区間の要素数 */;
    let ans_8 = (r - 1) - (l - 1) + 1/* 0-indexedの閉区間の要素数 */;
    let ans_9 = r - (l - 1)/* 0-indexedの半開区間の要素数 */;
    println!("{ans_7}");
    println!("{ans_8}");
    println!("{ans_9}");
}

fn suburi_5() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let s = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
    let l = 3;
    let r = 6;

    let mut ans_13 = Vec::new();
    for i in l..=r {
        ans_13.push(a[i - 1]);
    }

    let mut ans_14 = Vec::new();
    for i in l - 1..r {
        ans_14.push(a[i]);
    }

    let mut c_15 = Vec::new();
    for i in l..=r {
        c_15.push(s[i - 1]);
    }
    let ans_15: String  = c_15.iter().collect();

    let mut c_16 = Vec::new();
    for i in l - 1..r {
        c_16.push(s[i]);
    }
    let ans_16: String = c_16.iter().collect();

    println!("{:?}", ans_13);
    println!("{:?}", ans_14);
    println!("{ans_15}");
    println!("{ans_16}");
}



fn main() {
    suburi_3();
    println!("");
    suburi_4();
    suburi_4_2();
    println!("");
    suburi_5();
}
//0272_20261206_素振り