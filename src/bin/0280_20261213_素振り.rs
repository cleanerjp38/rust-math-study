fn suburi_8() {
    let a: [u64; 8] = [3, 7, 12, 4, 19, 23, 8, 5];
    let n = a.len();

    let k: usize = 3;

    let mut sum: u64 = a[0..k].iter().sum();
    let mut max_sum = 0;
    let mut left = 0;
    let mut right = 0;

    for l in 0..n + 1 - k {
        let r = l + k - 1;

        if l != 0 {
            sum -= a[l - 1];
            sum += a[r];
        }

        if sum > max_sum {
            left = l;
            right = r;
            max_sum = sum;
        }
    }

    println!("{max_sum}");
    println!("{} {}", left, right);
}

fn suburi_9() {//境界条件を書けなかったが、今日はここまで
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 15;

    let mut sum = a[0];
    let mut r = 1;

    for l in 0..n {
        if l != 0 {
            sum -= a[l - 1];
        }

        while r < n && sum + a[r] <= x {
            sum += a[r];
            r += 1;
        }

        let count = r - l;

        println!("{} {} {} {}", l, r - 1, count, sum);
    }

    // for l in 0..n {
    //     let mut count = 0;
    //     let mut right = l;
    //     let mut sum = 0;

    //     if a[l] <= x {
    //         sum = a[l];
    //         count += 1;
    //         for r in l + 1..n {
    //             sum += a[r];

    //             if sum > x {
    //                 sum -= a[r];
    //                 break;
    //             }
    //             count += 1;
    //             right = r;
    //         }
    //     } 

    //     if count == 0{
    //         println!("No");
    //         continue;
    //     }

    //     println!("{} {} {} {}", l, right, count, sum);
    // }
}

fn main() {
    suburi_8();
    println!();
    suburi_9();
}
//0280_20261213_素振り