use crate::shoot::Shoot;

pub struct Bench {
    tries: u32,
    shoot: Shoot,
}

impl Bench {
    pub fn new(tries: u32, shoot: Shoot) -> Bench {
        Bench {
            tries: tries,
            shoot: shoot,
        }
    }

    pub fn run(&self) -> f32 {
        let mut made = 0;
        for _ in 0..self.tries {
            let vx = self.shoot.get_vx() + (rand::random::<f32>() - 0.5) * 0.1;
            let vy = self.shoot.get_vy() + (rand::random::<f32>() - 0.5) * 0.1;

            if self.shoot.is_bucketed(vx, vy) {
                made += 1;
            }
        }
        (made as f32) / (self.tries as f32)
    }
}
