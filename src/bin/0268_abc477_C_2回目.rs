use proconio::input;
use proconio::marker::Chars;

fn main() {
    input! {
        q: usize,
        s: Chars,
        t: Chars,
        querys: [(usize, usize); q],
    }

    let mut t_vec = Vec::new();

    if s.len() < t.len() {
        for _ in 0..q {
            println!("No");
        }
        return;
    }

    // 'point: for i in 0..(s.len() - t.len()) {
    'point: for i in 0..(s.len() - t.len() + 1) {
        if t[0] == s[i] {
            for j in 0..t.len() {
                if t[j] != s[i + j] {
                    continue 'point;
                }
            }
            t_vec.push(i);
        }
    }


    for (l ,r) in querys {
        if r - l + 1 < t.len() {
            println!("No");
            continue;
        }

        let a_l = t_vec.partition_point(|&v| v < l - 1);
        // let a_r = t_vec.partition_point(|&v| v <= r - 1);
        let a_r = t_vec.partition_point(|&v| v <= r - t.len());

        if a_r > a_l {
            println!("Yes");
        } else {
            println!("No");
        }
    }
}
//0268_abc477_C_2回目
//インデックスの位置にいつもこんがらがる…




//---以下は素振り前のコード

// fn main() {
//     input! {
//         q: usize,
//         s: Chars,
//         t: Chars,
//         querrys: [(usize, usize); q],
//     }

//     let mut t_vec: Vec<usize> = Vec::new();//部分文字列の出現位置の配列

//     'point: for i in 0..s.len() {
//         if t[0] == s[i] {
//             for j in 0..t.len() {
//                 if t[j] != s[i + j] {
//                     continue 'point;
//                 }
//                 t_vec.push(j);
//             }
//         }
//     }

//     for (a, b) in querrys {

//     }
// }


// 文字列s内に、部分文字列tの最初の文字を探す
// t[i] == s[i]のとき、forループを回す
// for j in 0..t.len()
// そのとき、t[j] == s[i] が完走すれば、s内に存在する
// その最初のjを配列に保持していく
// クエリの(a, b)において、b - a + 1 >= j かつ a <= j <= bならば、Yes

// ループの回し方
// for i in ~ 4*10^5
//     for j in t.len() 10
// 配列が最大4*10^6

// for x in 0..q 2*10^5
// 4*10^6*2*10^5 = 8*10^11　なので、計算量があふれる気がする
