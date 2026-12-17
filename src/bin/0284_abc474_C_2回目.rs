use proconio::input;
use std::collections::HashSet;

fn main() {
    input! {
        n: usize,
        q: usize,
        p: [u64; n],
        querys: [u64; q],
    }

    let mut set = HashSet::new();
    let mut a_vec = Vec::new();

    for a in querys.iter().rev() {
        if set.insert(a) {
            a_vec.push(a);
        }
    }

    let mut remove_p: Vec<&u64> = p.iter().filter(|&x| !set.contains(x)).collect();

    a_vec.reverse();

    for a_rev in a_vec {
        remove_p.push(a_rev);
    }

    for ans in remove_p {
        print!("{} ", ans);
    }
}
//0284_abc474_C_2回目