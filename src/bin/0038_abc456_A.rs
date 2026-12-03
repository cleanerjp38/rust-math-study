use std::io;

fn get_intput() -> i32 {
    let mut input =String::new();
    io::stdin().read_line(&mut input).expect("INPUT Error");
    input.trim().parse().expect("OUTPUT Error")
}

struct DiceSumCheck {
    target_x: i32,
}

impl DiceSumCheck {
    fn new() -> Self {
    Self { target_x: (get_intput()) }
    }

    fn is_possible(&self) -> bool {
    self.target_x >= 3 && self.target_x <= 18// 『&&』は『かつ』
    }
}

fn main() {
    let checker = DiceSumCheck::new();

    if checker.is_possible() {//ここは返り値がboolだからifで分岐している
        print!("Yes");
    } else {
        print!("No");
    }
}
//0038_abc456_A