use proconio::input;
use std::collections::VecDeque;

fn main() {
    input! {
        n: usize, 
        mut a: [i64; n],
    }

    let mut queue_plus = VecDeque::new();
    let mut queue_minus = VecDeque::new();

    a.sort();

    for x in a {
        if x < 0 {
            queue_minus.push_front(x);
        } else {
            queue_plus.push_back(x);
        }
    }

    let mut dist: i64 = 0;
    let mut curr = 0;

    while !queue_minus.is_empty() && !queue_plus.is_empty() {
        let minus = *queue_minus.front().unwrap();
        let plus = *queue_plus.front().unwrap();
        let mut move_left = false;

        if (minus - curr).abs() <= (plus - curr).abs() {
            dist += (minus - curr).abs();
            curr = minus;
            move_left = true;
        } else {
            dist += (plus - curr).abs();
            curr = plus;
            move_left = false;
        }

        if move_left {
            queue_minus.pop_front();
        } else {
            queue_plus.pop_front();
        }
    }

    if queue_minus.is_empty() {
        for x in queue_plus {
            dist += x - curr;
            curr = x;
        }
    } else {
        for x in queue_minus {
            dist += (x - curr).abs();
            curr = x;
        }
    }

    println!("{dist}");
}
//0297_abc471_C