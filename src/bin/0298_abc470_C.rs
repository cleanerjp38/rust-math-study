use std::io::{self, Read};

fn main () {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut iter = input.trim().split_whitespace();
    let n: usize = iter.next().unwrap().parse().unwrap();
    let q: usize = iter.next().unwrap().parse().unwrap();

    let mut n_vec: Vec<u64> = vec![0; n];
    let mut used_idx: Vec<usize> = Vec::new();
    let mut ans = 0;

    for _ in 0..q {
        let a: u32 = iter.next().unwrap().parse().unwrap();

        if a == 1 {
            let b: usize = iter.next().unwrap().parse().unwrap();
            ans ^= n_vec[b - 1];

            if n_vec[b - 1] == 0 {
                used_idx.push(b - 1);
            }

            n_vec[b - 1] += 1;
            ans ^= n_vec[b - 1];

        } else {
            for &idx in &used_idx {
                if n_vec[idx] >= 1 {
                    ans ^= n_vec[idx];
                    n_vec[idx] -= 1;
                    ans ^= n_vec[idx];
                }
            }

            used_idx.retain(|&x| n_vec[x] != 0);
        }

        println!("{ans}");
    }
}
//0298_abc470_C