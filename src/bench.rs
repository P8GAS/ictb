use crate::shot::Shot;

pub struct Bench {
    tries: u32,
    shot: Shot,
}

impl Bench {
    pub fn new(tries: u32, shot: Shot) -> Bench {
        Bench {
            tries: tries,
            shot: shot,
        }
    }

    pub fn run(&self) -> f32 {
        let mut made: i32 = 0;
        for _ in 0..self.tries {
            let vx: f32 = self.shot.get_vx() + (rand::random::<f32>() - 0.5) * 0.1;
            let vy: f32 = self.shot.get_vy() + (rand::random::<f32>() - 0.5) * 0.1;

            if self.shot.is_bucketed(vx, vy) {
                made += 1;
            }
        }
        (made as f32) / (self.tries as f32)
    }
}
