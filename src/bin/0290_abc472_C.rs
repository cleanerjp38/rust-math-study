use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        k: u64,
        a: [u64; n],
    }

    let mut sum = 0;
    let mut kcal = Vec::new();

    for i in 0..m {
        sum += a[i];

        if sum > k {
            sum -= a[i];
            kcal.push(0);
            println!("No");
            continue;
        }

        kcal.push(a[i]);
        println!("Yes");
    }

    for i in m..n {
        sum -= kcal[i - m];
        sum += a[i];

        if sum > k {
            sum -= a[i];
            kcal.push(0);
            println!("No");
            continue;
        }

        kcal.push(a[i]);
        println!("Yes");
    }
}
//0290_abc472_C