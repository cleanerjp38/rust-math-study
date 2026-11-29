use proconio::input;

fn main() {
    input! {
        n: usize,
        k: usize,
        a: [u64; n],
    }

    let mut a_sort = a.clone();
    a_sort.sort();

    let mut left = 0;
    let mut right = 0;

    for i in 0..n {
        if a[i] != a_sort[i] {
            left = i;
            break;
        }
    }

    for j in (0..n).rev() {
        if a[j] != a_sort[j] {
            right = j;
            break;
        }
    }

    if right + 1 - left <= k {
        println!("Yes");
    } else {
        println!("No");
    }
}
//0267_abc478_C_2回目

// もう一つ配列をコピーし、昇順にソートする
// 2つの配列を1つずつ見ていく
// 前からa[i] == b[i] で見ていき、!=のときのiを記録
// 後ろからも見ていき、!= のときのjを記録
// j- i <= kならばOK