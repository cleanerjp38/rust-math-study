use std::io;

fn get_input() -> i32 {
    let mut input_n = String::new();
    io::stdin().read_line(&mut input_n).expect("INPUT Error");

    let n: i32 = input_n.trim().parse().expect("OUTPUT Error");
    n
}

struct MinimumMultiple {
    n: i32,
}

impl MinimumMultiple {
    fn new() -> Self {
        Self { n: (get_input()) }
    }

    fn find_answer(&self) -> i32 {
        if self.n % 2 == 0 {
            self.n
        } else {
            self.n * 2
        }
    }
}

fn main() {
    let method = MinimumMultiple::new();
    let result = method.find_answer();
    println!("{}", result);
}
//0037_MinimumMultiple