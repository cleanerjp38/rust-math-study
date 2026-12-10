use proconio::input;

fn main() {
    input! {
        n: usize, //1-indexed
        s: usize, //1-indexed
        l: u64,
        a: [u64; n - 1],
    }

    let mut max_count = 1;//街に訪れた回数の最大値
    let mut l_dist: u64 = a[0..s -1].iter().sum();
    for i in 0..s - 1 {
        let mut count = 1;//最初の街にいるので、1スタート

        //左端からsまでの距離を計算する
        if i != 0 {
            l_dist -= a[i - 1];
        }

        if l_dist <= l {
            count += s - i - 1;
        } else {
            continue;
        }

        if l_dist <= l  && s != n {
            let mut r_dist = 0;

            'left: for j in s - 1..n - 1 {
                r_dist += a[j];

                if l_dist * 2 + r_dist <= l {
                    count += 1;
                } else {
                    break 'left;
                }
            }
        }

        max_count = max_count.max(count);
    }   



    if s != n {
        let mut r_dist: u64 = a[s - 1..n - 1].iter().sum();
        for j in (s - 1..n - 1).rev() {
            let mut count = 1;
            if j != n - 2 {
                r_dist -= a[j + 1];
            }

            if r_dist <= l {
                count += j + 1 - (s - 1);
            } else {
                continue;
            }

            if r_dist <= l {
                let mut l_dist = 0;

                'right: for i in (0..s - 1).rev() {
                    l_dist += a[i];

                    if r_dist * 2 + l_dist <= l {
                        count += 1;
                    } else {
                       break 'right; 
                    }
                }
            }

            max_count = max_count.max(count);
        }
    }

    println!("{max_count}");
}
//0276_abc475_C_2回目