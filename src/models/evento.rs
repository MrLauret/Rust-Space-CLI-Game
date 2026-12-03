#[derive(PartialEq)]
pub enum Evento {
    Tormenta,
    AtaqueAlien,
    ChoqueAsteroide
}

impl Evento {
    pub fn random() -> Option<Evento> {
        let rng = rand::random_range(0..=5);
        match rng {
            0 => Some(Evento::Tormenta),
            1 => Some(Evento::AtaqueAlien),
            _ => None
        }
    }
}