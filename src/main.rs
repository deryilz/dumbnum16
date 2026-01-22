mod dumb;

use dumb::DumbNum;

fn main() {
    let mut n = DumbNum::from(1_000_000);

    for _ in 0..40_000 {
        n += DumbNum::from(250);
    }

    println!("Result is {n}");
    println!("{n:?}");
}
