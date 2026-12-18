use proconio::input;

fn main() {
    input! {
        nk: (u32, u32),
    }

    let n = nk.0;
    let k = nk.1;

    let ans = n + 1 - k;

    println!("{ans}");
}
//0289_abc469_A