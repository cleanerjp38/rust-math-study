use proconio::input;

fn main() {
    input! {
        n: u32,
    }

    for i in 1..=n {
        if i % 3 == 0 {
            println!("Fizz");
        } else {
            println!("{i}");
        }
    }
}
//0288_abc470_A