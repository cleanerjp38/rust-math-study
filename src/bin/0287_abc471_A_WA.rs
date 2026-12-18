use proconio::input;

fn main() {
    input! {
        ab: (u32, u32),
        // a: u32,
        // b: u32, これもできるらしい
    }

    let a = ab.0;
    let b = ab.1;

    //WA
    if a + b == 9 || a - b == 9 || a * b == 9 || a / b == 9 {
        println!("Nine");
    } else {
        println!("Nein");
    }

    //AC
    // if a + b == 9 || a  == 9 + b || a * b == 9 || a == 9 * b {
    //     println!("Nine");
    // } else {
    //     println!("Nein");
    // }
}
//0287_abc471_A_WA