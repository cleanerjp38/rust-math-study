fn suburi_9_e() {
    let a: [u64; 6] = [3, 7, 2, 4, 9, 1];
    let n = a.len();

    let x: u64 = 15;

    let mut l: usize = 0;
    let r: usize = n;
    let mut sum: u64 = a.iter().sum();

    println!("{} {} {} {} {:?}", l, r, r - l, sum, &a[0..r]);

    while sum > x && l < n {
        sum -= a[l];
        l += 1;

        let dist = r - l;

        println!("{} {} {} {} {:?}", l, r, dist, sum, &a[l..r]);
    }
}

fn suburi_9_f() {
    let a: [u64; 6] = [3, 7, 2, 4, 9, 1];
    let n = a.len();

    let x: u64 = 10;

    let mut l: usize = 0;
    let mut sum: u64 = 0;

    for r in 1..=n {
        sum += a[r - 1];

        while sum > x && l < r {
            sum -= a[l];
            l += 1;
        }

        let dist = r - l;
        
        println!("{} {} {} {} {:?}", l, r, dist, sum, &a[l..r]);
    }
}

fn suburi_9() {
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 5;

    let mut r = 0;
    let mut sum = 0;

    for l in 0..n {
        // if l != 0 {
        //     sum -= a[l - 1]
        // }

        // while r < n && sum + a[r] <= x {
        //     r += 1;
        //     sum += a[r - 1];
        // }

        // if l == r {
        //     r += 1;
        //     sum += a[r - 1];
        //     println!("No");
        //     continue;
        // }

        while r < n && sum + a[r] <= x {
            r += 1;
            sum += a[r - 1];
        }

        if l == r {
            r += 1;
            println!("No");
            continue;
        }

        let dist = r - l;

        println!("{} {} {} {}", l, r - 1, dist, sum);

        sum -= a[l];
    }
}

fn main() {
    suburi_9_e();
    println!();
    suburi_9_f();
    println!();
    suburi_9();
}
//0282_20261214_素振り