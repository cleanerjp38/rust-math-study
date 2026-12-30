use proconio::input;
use proconio::marker::Chars;

fn main() {
    input! {
        n: usize,
        s: Chars,
    }

    let mut x_position = Vec::new();

    for (idx, &c) in s.iter().enumerate() {
        if c == 'x' {
            x_position.push(idx + 1);
        }
    }

    for k in 1..=n {
        if k <= x_position.len() {
            println!("{}", x_position[k - 1]);
        } else {
            println!("{n}");
        }
    }
    

    //--- 以下は計算量でNGだったコード ---
    // for i in 0..n {
    //     let mut chances = s.iter().take(i + 1).filter(|&&x| x == 'o').count();

    //     let mut fukuro = i + 1;
    //     while chances != 0 && fukuro < n {
    //         chances -= 1;

    //         match s[fukuro] {
    //             'o' => {
    //                 chances += 1;
    //                 fukuro += 1;
    //             }
    //             _ => {
    //                 fukuro += 1;
    //             }
    //         }
    //     }

    //     println!("{fukuro}");
    // }
}
//0299_abc469_C