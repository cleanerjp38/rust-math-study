fn suburi_1() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let ans_1 = a.len();//配列aの要素数
    let ans_2 = 0;//配列aの最初の要素のインデックス
    let ans_3 = a.len() - 1;//配列aの最後の要素のインデックス
    let ans_4 = a[0];//配列の最初の要素
    let ans_5 = a[a.len() - 1];//配列の最後の要素
    let ans_6 = (a.len() - 1) - 0;//配列の最後から最初のインデックスを引いた値

    println!("{ans_1}");
    println!("{ans_2}");
    println!("{ans_3}");
    println!("{ans_4}");
    println!("{ans_5}");
    println!("{ans_6}");
}

fn suburi_2() {
    let a = [3, 7, 12, 15, 19, 23, 28, 35];
    let x = 3;

    let ans_7 = x - 1;//0-indexedへの変換
    // let ans_8 = a[x];
    let ans_8 = a[x - 1];//X番目の要素の値
    let ans_9 = x - 1;//前にある要素の個数
    let ans_10 = a.len() - x;//後ろにある要素の個数

    println!("{ans_7}");
    println!("{ans_8}");
    println!("{ans_9}");
    println!("{ans_10}");
}

fn main() {
    suburi_1();
    suburi_2();
}
//0271_20261205_素振り