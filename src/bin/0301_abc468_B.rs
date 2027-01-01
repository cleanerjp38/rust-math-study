use proconio::input;
use proconio::marker::Chars;

fn main() {
    input! {
        m: usize,
        d: usize, 
        s: Chars,
    }

    let mut count = 0;
    
    for i in 0..m {
        let mut security = false;

        for j in 0..m {
            if s[j] == 'G' {
                if i.abs_diff(j) <= d {
                    security = true;
                    break;
                }
            }
        }

        if !security {
            count += 1;
        }
    }

    println!("{count}");
}
//0301_abc468_B