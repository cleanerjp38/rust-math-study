// fn suburi_1() {
//     let n = 7;
//     let x = 13;
//     let a = [2, 5, 8, 10, 13, 17, 21];

//     let mut left = 0;//左端
//     let mut right = n;//右端

//     while left <= right {
//         let mid = (left + right) / 2;//真ん中
//         if a[mid] < x {
//             left = mid + 1;
//         }

//         if a[mid] > x {
//             right = mid - 1;
//         }

//         if a[mid] == x {
//             println!("Yes");
//             break;
//         }
//     }
// }

// 両端を足して2で割ると、配列の真ん中のインデックスを得られる
// ex) (7 + 0) / 2 = 3 （usizeなので、小数点以下切り捨て）
// a[mid] < x の場合、midの右側にxがある　左端をmid + 1にずらす
// a[mid] > x の場合、midの左側にxがある　右端をmid - 1にずらす
// a[mid] = x になったらOK

fn suburi_1_2() {
        let n = 7;
    let x = 1;
    let a = [2, 5, 8, 10, 13, 17, 21];

    let mut left = 0;//左端
    let mut right = n - 1;//インデックスなので1引く

    while left <= right {
        let mid = (left + right) / 2;//真ん中
        if a[mid] < x {
            left = mid + 1;
        }

        if mid != 0 && a[mid] > x {
            right = mid - 1;
        }

        if a[mid] == x {
            println!("Yes");
            return;
        }

        if a[mid] > x && mid == 0 {
            break;
        }
    }

    println!("No");
}
// 境界条件とアンダーフローが足りていなかったので追加


fn suburi_2() {
    let n = 8;
    let x = 23;
    let a = [3, 7, 12, 15, 19, 23, 28, 35];

    let mut left = 0;
    let mut right = n - 1;

    while left <= right {
        let mid = (right + left) / 2;

        if a[mid] == x {
            println!("{mid}");
            return;
        }

        if a[mid] < x {
            left = mid +1;
        }

        if mid != 0 && a[mid] > x {
            right = mid - 1;
        }

        if mid == 0 && a[mid] > x {
            break;
        }
    }

    println!("-1");
}


fn suburi_3() {
    let n = 8;
    let x = 40;
    let a = [3, 7, 12, 15, 19, 23, 28, 35];

    let mut left = 0;
    let mut right = n - 1;

    while left <= right {
        let mid = (left + right) / 2;

        if a[mid] == x {
            println!("{}", a[mid]);
            return;
        }

        if a[mid] < x {
            left = mid + 1;
        }

        if mid != 0 && a[mid] > x {
            right = mid - 1;
        }

        if mid == 0  && a[mid] > x {
            println!("{}", a[mid]);
            return;
        }
    }

    if left == n {
        println!("-1");
        return;
    }

    if a[right] < x && x  < a[left] {//この条件式は無くても成立する
        println!("{}", a[left]);
    }
}

fn suburi_4() {
    let n = 8;
    let x = 19;
    let a = [3, 7, 12, 15, 19, 23, 28, 35];

    let mut left = 0;
    let mut right = n - 1;
    
    while left <= right {
        let mid = (right + left) / 2;

        // if mid != n - 1 && a[mid] == x {
        //     println!("{}", a[mid + 1]);
        // } 

        if mid == n - 1 && a[mid] > x {
            println!("{}", a[mid]);
            return;
        } else if mid == n - 1 && a[mid] <= x {
            println!("-1");
            return;
        }

        // if a[mid] < x {
        //     left = mid + 1;
        // }

        if mid != n - 1 && a[mid] <= x {
            left = mid + 1;
        }

        if mid != 0 && a[mid] > x {
            right = mid - 1 
        }

        if mid == 0 && a[mid] > x {
            println!("{}", a[mid]);
            return;
        }
    }

    if left == n {
        println!("-1");
        return;
    }

    println!("{}", a[left]);
}

fn main() {
    suburi_1_2();
    suburi_2();
    suburi_3();
    suburi_4();
}
//0269_20261130_1201_1202_素振り
