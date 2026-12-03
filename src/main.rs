mod shoot;

use shoot::Shoot;

fn main() {
    let test: Result<Shoot, &str> = Shoot::new(2.1, 4.5, 7.24, 3.048);

    match test {
        Ok(shoot) => {
            println!("Rising time : {:.2} s", shoot.get_rising_time());
            println!("Falling time : {:.2} s", shoot.get_falling_time());
            println!("Horizontal speed : {:.2} m/s", shoot.get_vx());
            println!("Vertical speed : {:.2} m/s", shoot.get_vy());
            println!("Is bucketed for these speeds : vx {:.2} m/s, vy {:.2} m/s", shoot.get_vx(), shoot.get_vy());
            println!("{}", shoot.is_bucketed(shoot.get_vx(), shoot.get_vy()));
            println!("Is bucketed for these speeds : vx {:.2} m/s, vy {:.2} m/s", 5.7, 6.7);
            println!("{}", shoot.is_bucketed(5.7, 6.7))

        }
        Err(e) => {
            eprintln!("Error: {}", e);
        }
    }
}
