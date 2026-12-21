use proconio::input;
use proconio::marker::Chars;

fn main() {
    input! {
        n: usize,
        s: Chars,
    }

    if n == 1 && s[0] == 'x' {
        println!("1");
        return;
    }

    if n == 2  && s[0] == 'x' && s[1] == 'x' {
        println!("2");
        return;
    }
    
    let mut count = 0;

    if 2 < n { 

    if s[0] == 'x' && s[1] == 'x' {
        count += 1;
    }

        for a in 0..n - 2 {
        
            if s[a] == 'x' && s[a + 1] == 'x' && s[a + 2] == 'x' {
                count += 1;
            }
        }

        if s[n - 2] == 'x' && s[n - 1] == 'x' {
            count += 1;
        }
    }

    println!("{count}");
}
//0293_abc469_B