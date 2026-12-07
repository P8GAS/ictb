mod bench;
mod shoot;

use bench::Bench;
use shoot::Shoot;

fn main() {
    let shoot: Shoot = Shoot::new(2.1, 4.5, 7.24, 3.048).unwrap();
    let bench: Bench = Bench::new(10000, shoot);

    println!("{}", bench.run());
}
