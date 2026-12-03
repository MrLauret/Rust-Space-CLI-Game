use serde::{Serialize, Deserialize};
use rand::{RngExt};
use std::fmt;
use std::fmt::Display;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Temperatura {
    Segura,
    Peligrosa
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Atmosfera {
    Respirable,
    NoRespirable
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Radiacion {
    Baja,
    Media,
    Alta
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Recurso {
    Combustible,
    Alimento,
    Minerales
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Planeta {
    pub id: u32,
    pub saqueado: bool,
    pub atmosfera: Atmosfera,
    pub temperatura: Temperatura,
    pub radiación: Radiacion,
    pub distancia: u32, // días
    pub recursos: Vec<Recurso>,
    pub riesgo: u32
}

impl Planeta {
    pub fn new() -> Planeta {
        let mut rng = rand::rng();

        let (temperatura, atmosfera, radiación, distancia, recursos) = (
            Temperatura::random(),
            Atmosfera::random(),
            Radiacion::random(),
            rng.random_range(1..7),
            Recurso::random()
        );
        let mut riesgo = 0;
        if atmosfera == Atmosfera::NoRespirable { riesgo += 35 }
        if temperatura == Temperatura::Peligrosa { riesgo += 35 }
        if radiación == Radiacion::Media { riesgo += 15 }
        else if radiación == Radiacion::Alta { riesgo += 30 }

        Planeta {
            id: 0,
            temperatura: temperatura,
            saqueado: false,
            atmosfera: atmosfera,
            radiación: radiación,
            distancia: distancia,
            recursos: recursos,
            riesgo: riesgo
        }
    }

    pub fn start() -> Vec<Planeta> {
        let mut vec = Vec::new();

        for _ in 0..50 {
            vec.push(Planeta::new());
        }

        vec
    }
}

impl Temperatura {
    pub fn random() -> Self {
        let mut rng = rand::rng();
        match rng.random_range(0..2) {
            0 => Temperatura::Segura,
            _ => Temperatura::Peligrosa
        }
    }
}

impl Atmosfera {
    pub fn random() -> Self {
        let mut rng = rand::rng();
        match rng.random_range(0..2) {
            0 => Atmosfera::Respirable,
            _ => Atmosfera::NoRespirable
        }
    }
}

impl Radiacion {
    pub fn random() -> Self {
        let mut rng = rand::rng();
        match rng.random_range(0..3) {
            0 => Radiacion::Alta,
            1 => Radiacion::Media,
            _ => Radiacion::Baja
        }
    }
}

impl Recurso {
    pub fn random() -> Vec<Self> {
        let mut vec = Vec::new();
        let mut rng = rand::rng();
        let mut count = 0;

        loop {
            count += 1;

            if count == 4 {
                return vec;
            }

            match rng.random_range(0..3) {
                0 => vec.push(Recurso::Minerales),
                1 => vec.push(Recurso::Alimento),
                _ => vec.push(Recurso::Combustible),
            }

            match rng.random_range(0..=2) {
                0 => {return vec}
                1 => {return vec}
                _ => {continue}
            }
        }
    }
}

impl Display for Atmosfera {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Atmosfera::NoRespirable => "No respirable",
            Atmosfera::Respirable => "Respirable"
        };
        write!(f, "{}", texto)
    }
}

impl Display for Radiacion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Radiacion::Baja => "Baja",
            Radiacion::Media => "Media",
            Radiacion::Alta => "Alta"
        };
        write!(f, "{}", texto)
    }
}

impl Display for Recurso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Recurso::Alimento => "Alimento",
            Recurso::Minerales => "Minerales",
            Recurso::Combustible => "Combustible"
        };
        write!(f, "{}", texto)
    }
}

impl Display for Temperatura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Temperatura::Peligrosa => "Peligrosa",
            Temperatura::Segura => "Segura",
        };
        write!(f, "{}", texto)
    }
}