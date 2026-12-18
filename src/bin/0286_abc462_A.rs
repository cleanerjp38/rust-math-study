use proconio::input;

fn main() {
    input! {
        s: String,
    }

    let s_bytes = s.as_bytes().to_vec();
    let mut num = Vec::new();

    for i in s_bytes {
        if 47 < i && i < 58 {
            num.push(i);
        }
    }

    let ans = String::from_utf8(num).unwrap();

    //以下の書き方のほうがシンプルで良いらしい
    // let ans: String = s.chars()
    // .filter(|c| c.is_ascii_digit())
    // .collect();


    println!("{ans}");
}
//0286_abc462_A