#[derive(PartialEq)]
pub enum Evento {
    Tormenta,
    AtaqueAlien,
    ChoqueAsteroide
}

impl Evento {
    pub fn random(chance: u32) -> Option<Evento> {
        let rng = rand::random_range(0..3);
        if rand::random_range(0..100) < chance {
            match rng {
                0 => Some(Evento::Tormenta),
                1 => Some(Evento::AtaqueAlien),
                2 => Some(Evento::ChoqueAsteroide),
                _ => None
            }
        } else {
            None
        }
    }
}