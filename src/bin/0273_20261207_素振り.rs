    fn suburi_6() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let i = 2;
    let k = 4;

    let ans_1 = i;
    let ans_2 = k - 1 + i;
    let ans_3 = i;
    let ans_4 = k + i;
    let ans_5: Vec<&i32> = a[i..=(k + i - 1)].iter().collect();
    let ans_6: Vec<&i32> = a[i..(k + i)].iter().collect();
    // let ans_5 = &a[i..=i + k - 1];
    // let ans_6 = &a[i..i + k];

    println!("{ans_1}");//0-indexedの閉区間の左端
    println!("{ans_2}");//0-indexedの閉区間の右端
    println!("{ans_3}");//0-indexedの半開区間の左端
    println!("{ans_4}");//0-indexedの半開区間の右端
    println!("{:?}", ans_5);//閉区間を利用した部分配列
    println!("{:?}", ans_6);//半開区間を利用した部分配列
}

fn suburi_7() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let j: usize = 5;
    let k: usize = 4;

    let ans_7 = j + 1 - k;
    let ans_8 = j;
    let ans_9 = j + 1 - k;
    let ans_10 = j + 1;
    let ans_11 = &a[(ans_7)..=(ans_8)];
    let ans_12 = &a[(ans_9)..(ans_10)];

    println!("{ans_7}");//0-indexedの閉区間の左端
    println!("{ans_8}");//0-indexedの閉区間の右端
    println!("{ans_9}");//0-indexedの半開区間の左端
    println!("{ans_10}");//0-indexedの半開区間の右端
    println!("{:?}", ans_11);//閉区間を利用した部分配列
    println!("{:?}", ans_12);//半開区間を利用した部分配列
}

fn suburi_8() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();
    let k = 3;

    for i in 0..=n - k {
        print!("{i} ");
        print!("{} ", i + k - 1);

        let mut ans_vec = Vec::with_capacity(k);
        for j in i..k + i {
            ans_vec.push(a[j]);
        }
        
        println!("{:?}", ans_vec);
    }
}

fn suburi_9() {
    let l1: usize = 1;
    let r1: usize = 5;
    let l2: usize = 3;
    let r2: usize = 7;

    if l1 <= l2 && r2 <= r1 {
        println!("Yes");
    } else {
        println!("No");
    }

    if l2 <= l1 && r1 <= r2 {
        println!("Yes");
    } else {
        println!("No");
    }

    if r1 < l2 || r2 < l1 {
        println!("No");
        println!("0");
    } else {
        println!("Yes");

        let l_max = l1.max(l2);
        let r_min = r1.min(r2);

        let ans = r_min + 1 - l_max;

        println!("{ans}");
    }
}

fn main() {
    suburi_6();
    println!("");
    suburi_7();
    println!("");
    suburi_8();
    println!("");
    suburi_9();
}
//0273_20261207_素振り