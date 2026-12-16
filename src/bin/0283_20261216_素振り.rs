fn suburi_10() {
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 16;
    let mut r = 0;
    let mut sum = 0;
    let mut max_dist = 0;
    let mut max_r = 0;
    let mut max_l = 0;
    let mut max_sum= 0;

    for l in 0..n {
        while r < n && sum + a[r] <= x {
            r += 1;
            sum += a[r - 1];

        }

        let dist = r - l;

        if dist == 0 {
            r += 1;
            continue;
        }

        if dist > max_dist {
            max_r = r - 1;
            max_l = l;
            max_dist = dist;
            max_sum = sum;
        }

        sum -= a[l];
    }

    if max_dist == 0 {
        println!("No");
        return;
    }

    println!("{} {} {} {}", max_dist, max_l, max_r, max_sum);
}

fn suburi_11() {
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 15;

    let mut r = 0;
    let mut count = 0;
    let mut sum = 0;

    for l in 0..n {
        while r < n && sum + a[r] <= x {
            r += 1;
            sum += a[r - 1];
        }

        if r == l {
            r += 1;
            continue;
        }

        count += r - l;

        sum -= a[l];
    }

    println!("{count}");
}

fn suburi_12() {
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 0;
    let y: u64 = 100;

    let mut r = 0;
    let mut sum = 0;
    let mut count = 0;
    let mut under_r = 0;
    let mut under_sum = 0;
    let mut under_flow = 0;

    for l in 0..n {        
        while r < n && sum + a[r] <= y  {
            r += 1;
            sum += a[r - 1];
        }

        count += r - l;

        if r == l {
            r += 1;
            continue;
        }

        sum -= a[l];
    }

    for l in 0..n {
        while under_r < n && under_sum + a[under_r] < x {
            under_r += 1;
            under_sum += a[under_r - 1];
        }

        under_flow += under_r - l;

        if under_r == l {
            under_r += 1;
            continue;
        }

        under_sum -= a[l];
    }


    count -= under_flow;

    println!("{count}");
}


fn main() {
    suburi_10();
    println!();
    suburi_11();
    println!();
    suburi_12();
}
//0283_20261216_素振り