use proconio::input;

fn main() {
    input! {
        n: usize,
        a: [u32; n],
    }

    let mut count = 0;

    for i in 1..n - 1 {
        if a[i - 1] < a[i] && a[i + 1] < a[i] {
            count += 1;
        }
    }

    println!("{count}");
}
//0300_abc468_A