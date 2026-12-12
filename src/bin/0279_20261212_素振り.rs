fn suburi_6() {
    let a: [u64; 8] = [3, 7, 12, 15, 19, 23, 28, 35];
    let _n = a.len();

    let r: usize = 5;
    let mut sum: u64 = a[0..=r].iter().sum();
    
    for l in 0..=r {
        let count = r + 1 - l;
        
        if l != 0 {
            sum -= a[l - 1];
        }

        println!("{} {} {} {}", l, r, count, sum);
    }
}

fn suburi_7() {
    let a: [u64; 8] = [3, 7, 12, 15, 19, 23, 28, 35];
    let n = a.len();

    let k: usize = 3;

    let mut sum: u64 = a[0..k].iter().sum();

    for l in 0..n + 1 - k {
        let r = l + k - 1;
        
        if l != 0 {
            sum += a[r];
            sum -= a[l - 1];
        }

        println!("{} {} {}", l, r, sum);
    }
}

fn main() {
    suburi_6();
    println!();
    suburi_7();
}
//0279_20261212_素振り