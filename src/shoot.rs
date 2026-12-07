use getset::{Getters, Setters};

const G: f32 = 9.81; // acceleration due to gravity in m/s^2
const BALL_RADIUS: f32 = 0.1194; // radius of the ball
const RIM_RADIUS: f32 = 0.2286; // diameter of the rim

#[derive(Getters, Setters)]
pub struct Shoot {
    #[getset(get, set)]
    start_height: f32, // starting height of the ball's center
    #[getset(get, set)]
    highest_point: f32, // highest point of the arc followed by the ball's center
    #[getset(get, set)]
    basket_distance: f32, // horizontal distance between the basket's center and the ball's center
    #[getset(get, set)]
    basket_height: f32, // height of the basket
}

impl Shoot {
    pub fn new(sh: f32, hp: f32, bd: f32, bh: f32) -> Result<Shoot, &'static str> {
        if sh <= 1.0 || sh > hp || bh <= 0.0 || bd <= 0.0 || hp <= bh { 
            return Err("Invalid parameters: start_height must be > 1.0 and <= highest_point, basket_height must be > 0.0, basket_distance must be > 0.0"); 
        }
        
        Ok(Shoot { 
            start_height: sh,
            highest_point: hp,
            basket_distance: bd,
            basket_height: bh 
        })
    }

    pub fn get_rising_time(&self) -> f32 {
        ((2.0 * (self.highest_point - self.start_height)) / G).sqrt()
    }

    pub fn get_falling_time(&self) -> f32 {
        ((2.0 * (self.highest_point - self.basket_height)) / G).sqrt()
    }

    pub fn get_vx(&self) -> f32 {
        self.basket_distance / (self.get_falling_time() + self.get_rising_time())
    }

    pub fn get_vy(&self) -> f32 {
        G * self.get_rising_time()
    }

    pub fn is_bucketed(&self, vx: f32, vy: f32) -> bool {
        let a: f32 = 1.0/2.0 * G;
        let b: f32 = -vy;
        let c: f32 = self.basket_height - self.start_height;

        let delta = b*b - 4.0*a*c;
        if delta <= 0.0 { false }
        else {
            let t: f32 = (-b + delta.sqrt()) / (2.0 * a);
            let x: f32 = vx * t;
            x <= self.basket_distance + RIM_RADIUS - BALL_RADIUS && x >= self.basket_distance - RIM_RADIUS + BALL_RADIUS
        }
    }
}

#[cfg(test)] 
mod tests {
    use super::*;

    macro_rules! assert_approx_eq {
        ($a:expr, $b:expr) => { assert_approx_eq!($a, $b, 1e-2) };
        ($a:expr, $b:expr, $ep:expr) => { assert!(($a - $b).abs() <= $ep, "assertion failed: {} != {}", $a, $b) };
    }

    #[test]
    fn shooting_basics() {
        let shoot: Shoot = Shoot::new(2.1, 4.5, 7.24, 3.048).unwrap();
        assert_approx_eq!(shoot.get_rising_time(), 0.7);
        assert_approx_eq!(shoot.get_falling_time(), 0.54);
        assert_approx_eq!(shoot.get_vx(), 5.82);
        assert_approx_eq!(shoot.get_vy(), 6.86);
    }

    #[test]
    fn buckets_made() {
        let shoot: Shoot = Shoot::new(2.1, 4.5, 7.24, 3.048).unwrap();
        assert_eq!(shoot.is_bucketed(shoot.get_vx(), shoot.get_vy()), true);
        assert_eq!(shoot.is_bucketed(5.7, 6.7), false);
    }
}