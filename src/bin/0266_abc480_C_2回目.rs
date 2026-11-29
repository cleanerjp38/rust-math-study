use proconio::input;

fn main() {
    input! {
        n: usize,
        k: u64,
        t: u64,
        mut a: [u64; n],//誰かがボタンを押してくれるタイミング
    }
    a.sort();//aを昇順にする

    let mut shower_time = 0;//シャワーが出終わる時間
    let mut button = 0;//自らボタンを押した回数

    for i in a {
        if t <= i {
            break;
        }

        if shower_time < i {
            button += (i - shower_time).div_ceil(k);
        }

        shower_time = i + k;
    }

    if shower_time < t{
        button += (t - shower_time).div_ceil(k);
    }

    println!("{button}");
}
// 0266_abc480_C_2回目

// シャワーが出ている間に誰かがボタンを押してくれたら、ボタンを自ら押す必要はない
// なので、shower_time < iのとき、自分でボタンを押す必要がある
// kで割り切れないときは、端数を切り上げる
// shower_time = i + kを次のループに持ち越して、次のiのときにボタンを押す必要があるか調べる
// 押してくれる人がいなくなってもまだtまで時間があるなら、自分で押していくことになる
// iがtより長くなるなら、breakで抜ける

// 素振りで練習したからか、素振り前よりかなり簡潔にコードを書けた

//問題文では、aは昇順でない場合もあるらしい
//if t <= shower_timeでは、最初のi1の時点でtを超えている場合を想定できない


//---以下は素振り後一回目の提出コード（間違い---）
// fn main() {
//     input! {
//         n: usize,
//         k: u64,
//         t: u64,
//         a: [u64; n],//誰かがボタンを押してくれるタイミング
//     }

//     let mut shower_time = 0;//シャワーが出ている時間
//     let mut button = 0;//自らボタンを押した回数

//     for i in a {
//         if t <= shower_time {
//             break;
//         }

//         if shower_time < i {
//             button += (i - shower_time).div_ceil(k);
//         }

//         shower_time = i + k;
//     }

//     if shower_time < t{
//         button += (t - shower_time).div_ceil(k);
//     }

//     println!("{button}");
// }



// ---以下は素振り前のコード
// fn main() {
//     input! {
//         n: usize,
//         k: u64,
//         t: u64,
//         a: [u64; n],
//     }

//     let mut count = 0;

//     //最初の自動ボタンまでに、何回主導で押すか
//     if a[0] > k {
//         if a[0] % k != 0 {
//             count += a[0] / k + 1;
//         } else {
//             count += a[0] / k;
//         }
//     } else if a[0] != 0 {
//         count += 1;
//     }

//     let mut dist_amari = 0;

//     for i in 1..n {
//         let current = a[i - 1];
//         let next = a[i];
//         let dist = next - current;

//         if next >= t {
//             let dist_t = t - current;

//             if current < t {//この条件式はいらない気がする
//                 if dist_t % k != 0 {
//                     count += dist_t / k + 1;
//                 } else {
//                     count += dist_t / k;
//                 }
//             }
//         } else {
//             dist_amari = t- next;
//         }

//         if dist > k {
//             if dist % k != 0 {
//                 count += dist / k + 1;
//             } else {
//                 count += dist / k;
//             }
//         }
//     }

//     if dist_amari > 0 {
//         if dist_amari % k != 0 {
//             count += dist_amari / k + 1;
//         } else {
//             count += dist_amari / k;
//         }
//     }

//     println!("{count}");

// }