fn suburi_9_a() {
    let a: [u64; 8] = [3, 7, 2, 4, 9, 1, 5, 8];
    let n = a.len();

    let x: u64 = 15;

    let l: usize = 0;
    let mut r: usize = 0;
    let mut sum: u64 = 0;

    while r < n && sum + a[r] <= x {
        sum += a[r];
        r += 1;
    }

    let dist = r - l;

    println!("{} {} {} {}", l, r, dist, sum);
}

fn suburi_9_b() {
    let a: [u64; 6] = [3, 7, 2, 4, 9, 1];
    let _n = a.len();

    let operations = [
        'R', 'R', 'R', 'L', 'R',
        'L', 'L', 'L', 'R', 'R',
    ];

    let mut l: usize = 0;
    let mut r: usize = 0;

    for q in operations {
        match q {
            'R' => {
                r += 1;
            }
            'L' => {
                l += 1;
            }
            _ => (),
        }

        let dist = r - l;
        let items = &a[l..r];

        println!("{} {} {} {:?}", l, r, dist, items);
    }
}

fn suburi_9_c() {
    let a: [u64; 6] = [3, 7, 2, 4, 9, 1];
    let _n = a.len();

    let operations = [
        'R', 'R', 'R', 'L', 'R',
        'L', 'L', 'L', 'R', 'R',
    ];

    let mut l: usize = 0;
    let mut r: usize = 0;
    let mut sum: u64 = 0;

    for q in operations {
        match q {
            'R' => {
                sum += a[r];
                r += 1;
            }
            'L' => {
                l += 1;
                sum -= a[l - 1];
            }
            _ => (),
        }

        let dist = r - l;
        let items = &a[l..r];

        println!("{} {} {} {} {:?}", l, r, dist, sum, items);
    }
}

fn suburi_9_d() {
    let a: [u64; 6] = [3, 7, 2, 4, 9, 1];
    let n = a.len();

    let operations = [
        'R', 'L', 'L', 'R', 'R',
        'L', 'L', 'L', 'R', 'R',
        'R', 'L', 'L',
    ];

    let mut l: usize = 0;
    let mut r: usize = 0;
    let mut sum: u64 = 0;

    for q in operations {
        match q {
            'R' => {
                if r != n {
                    sum += a[r];
                    r += 1;
                }
            }
            'L' => {
                if l != r && l != n {
                    l += 1;
                    sum -= a[l - 1];
                } else if l == r && l != n {
                    l += 1;
                    r += 1;
                }
            }
            _ => (),
        }

        let dist = r - l;
        let items = &a[l..r];

        println!("{} {} {} {} {:?}", l, r, dist, sum, items);
    }
}

fn main() {
    suburi_9_a();
    println!();
    suburi_9_b();
    println!();
    suburi_9_c();
    println!();
    suburi_9_d();
}
//0281_20261214_素振り