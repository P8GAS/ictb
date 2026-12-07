use getset::{Getters, Setters};

const G: f32 = 9.81; // acceleration due to gravity in m/s^2
const BALL_RADIUS: f32 = 0.1194;
const RIM_RADIUS: f32 = 0.2286;

#[derive(Getters, Setters, Clone)]
pub struct Shot {
    #[getset(get = "pub", set = "pub")]
    start_height: f32, // starting height of the ball's center
    #[getset(get = "pub", set = "pub")]
    highest_point: f32, // highest point of the arc followed by the ball's center
    #[getset(get = "pub", set = "pub")]
    basket_distance: f32, // horizontal distance between the basket's center and the ball's center
    #[getset(get = "pub", set = "pub")]
    basket_height: f32, // height of the basket
}

impl Shot {
    pub fn new(sh: f32, hp: f32, bd: f32, bh: f32) -> Result<Shot, &'static str> {
        if sh <= 1.0 || sh > hp || bh <= 0.0 || bd <= 0.0 || hp <= bh {
            return Err(
                "Invalid parameters: start_height must be > 1.0 and <= highest_point, basket_height must be > 0.0, basket_distance must be > 0.0",
            );
        }

        Ok(Shot {
            start_height: sh,
            highest_point: hp,
            basket_distance: bd,
            basket_height: bh,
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

    pub fn rim_touched(&self, vx: f32, vy: f32, side: f32) -> bool {
        let t_start: f32 = ((side - BALL_RADIUS) / vx).max(0.0);
        let t_end: f32 = (side + BALL_RADIUS) / vx;

        for i in 0..=50 {
            let part: f32 = i as f32 / 50.0;
            let t: f32 = t_start + part * (t_end - t_start);

            let x: f32 = vx * t;
            let y: f32 = self.start_height + vy * t - 0.5 * G * t * t;

            let dx: f32 = x - side;
            let dy: f32 = y - self.basket_height;

            if (dx * dx + dy * dy).sqrt() <= BALL_RADIUS {
                return true;
            }
        }
        false
    }

    pub fn is_bucketed(&self, vx: f32, vy: f32) -> bool {
        let a: f32 = 1.0 / 2.0 * G;
        let b: f32 = -vy;
        let c: f32 = self.basket_height - self.start_height;

        let delta = b * b - 4.0 * a * c;
        if delta <= 0.0 {
            false
        } else {
            let t = (-b + delta.sqrt()) / (2.0 * a);
            let x = vx * t;

            let in_between: bool = (x - self.basket_distance).abs() < RIM_RADIUS - BALL_RADIUS;
            let front_rim: f32 = self.basket_distance - RIM_RADIUS;
            let back_rim: f32 = self.basket_distance + RIM_RADIUS;

            in_between
                && !self.rim_touched(vx, vy, front_rim)
                && !self.rim_touched(vx, vy, back_rim)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! assert_approx_eq {
        ($a:expr, $b:expr) => {
            assert_approx_eq!($a, $b, 1e-2)
        };
        ($a:expr, $b:expr, $ep:expr) => {
            assert!(($a - $b).abs() <= $ep, "assertion failed: {} != {}", $a, $b)
        };
    }

    #[test]
    fn shoting_basics() {
        let shot: Shot = Shot::new(2.1, 4.5, 7.24, 3.048).unwrap();
        assert_approx_eq!(shot.get_rising_time(), 0.7);
        assert_approx_eq!(shot.get_falling_time(), 0.54);
        assert_approx_eq!(shot.get_vx(), 5.82);
        assert_approx_eq!(shot.get_vy(), 6.86);
    }

    #[test]
    fn buckets_made() {
        let shot: Shot = Shot::new(2.1, 4.5, 7.24, 3.048).unwrap();
        assert_eq!(shot.is_bucketed(shot.get_vx(), shot.get_vy()), true);
        assert_eq!(shot.is_bucketed(5.7, 6.7), false);

        let shot2: Shot = Shot::new(2.1, 3.06, 7.24, 3.048).unwrap();
        assert_eq!(
            shot2.rim_touched(
                shot2.get_vx(),
                shot2.get_vy(),
                shot2.basket_distance - RIM_RADIUS
            ),
            true
        );
        assert_eq!(shot2.is_bucketed(shot2.get_vx(), shot2.get_vy()), false);
        assert_eq!(
            shot.rim_touched(
                shot.get_vx() * 1.012,
                shot.get_vy(),
                shot.basket_distance + RIM_RADIUS
            ),
            true
        );

        let x = shot.basket_distance * 1.012;
        assert!((x - shot.basket_distance).abs() < RIM_RADIUS - BALL_RADIUS);

        assert_eq!(
            shot.is_bucketed(shot.get_vx() * 1.012, shot.get_vy()),
            false
        );
    }
}
