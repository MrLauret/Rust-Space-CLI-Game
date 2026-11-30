use core::fmt;
use std::fmt::Display;

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum Rol {
    Medico,
    Ingeniero,
    Capitan,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum Estado {
    Activo,
    Incapacitado,
    Ocupado
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Tripulante {
    pub nombre: String,
    pub id: u32,
    pub rol: Rol,
    pub estado: Estado
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Tripulacion {
    pub medico: Tripulante,
    pub ingeniero: Tripulante,
    pub capitan: Tripulante
}

impl Display for Rol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Rol::Medico => "Médico",
            Rol::Ingeniero => "Ingeniero",
            Rol::Capitan => "Capitán",
        };
        write!(f, "{}", texto)
    }
}

impl Display for Estado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Estado::Activo => "Activo",
            Estado::Incapacitado => "Incapacitado",
            Estado::Ocupado => "Ocupado"
        };
        write!(f, "{}", texto)
    }
}


impl Tripulante {
    pub fn from(nombre: String, id:u32, rol: Rol) -> Tripulante {
        Tripulante {
            nombre: nombre,
            id: id,
            rol: rol,
            estado: Estado::Activo,
        }
    }

    pub fn curar(&mut self) {
        self.estado = Estado::Activo
    }
}

impl Tripulacion {
    pub fn comienzo_tripulacion() -> Self {
        Tripulacion { 
            medico: Tripulante::from(String::from("Médico Medicalez"), 1, Rol::Medico),
            ingeniero: Tripulante::from(String::from("John I. Gieneria"), 2, Rol::Ingeniero),
            capitan: Tripulante::from(String::from("Doctor Zomboss"), 3, Rol::Capitan),
        }
    }
}