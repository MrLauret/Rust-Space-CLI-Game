use crate::models::tripulante::{Tripulacion};
use crate::models::tripulante::Estado::{self as EstadoTripulante};
use crate::utils::consola::{enter_para_continuar, limpiar_consola};
use serde::{Serialize, Deserialize};
use std::{io};
use std::{io::{Write}, time::Duration};
use crate::models::informes::{Informe, MisionInfo};

#[derive(Serialize, Deserialize, Debug)]
pub enum Estado {
    Bueno,
    Medio,
    Malo
}

#[derive(Serialize, Deserialize, Debug)]
pub enum Escudo {
    Operativo,
    Desactivado
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Tarea {
    Curar {nombre: String, dia:u32},
    Reparar {dia:u32}
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Nave {
    pub combustible: u8,
    pub integridad: u8,
    pub metal: u32,
    pub alimento: u32,
    pub dias_sin_comer: u32,
    pub escudos: Escudo,
    pub distancia_al_destino: u32,
    pub id_destino: u32,
    pub tripulantes: Tripulacion,
    pub estado_general: Estado,
    pub dia: u32,
    pub lista_tareas: Vec<Tarea>,
    pub mision_info: MisionInfo,
}

impl Nave {
    pub fn new() -> Nave {
        Nave {
            combustible: 100,
            integridad: 100,
            metal: 0,
            alimento: 100,
            dias_sin_comer: 0,
            escudos: Escudo::Operativo,
            distancia_al_destino: 0,
            id_destino: 0,
            tripulantes: Tripulacion::comienzo_tripulacion(),
            estado_general: Estado::Bueno,
            dia: 1,
            lista_tareas: Vec::new(),
            mision_info: MisionInfo::new(),
        }
    }

    fn comer(&mut self) {
        if self.alimento == 0 {
            self.dias_sin_comer += 1;
            return;
        }
        let hambre_tripulantes = rand::random_range(15..=30);
        if self.alimento < hambre_tripulantes {
            self.alimento = 0;
            self.dias_sin_comer = 0
        } else {
            self.alimento -= hambre_tripulantes;
            self.dias_sin_comer = 0
        }
    }

    pub fn dormir(&mut self) {
        limpiar_consola();
        print!("Durmiendo\n");
        io::stdout().flush().unwrap();
        for _ in 0..3 {
            std::thread::sleep(Duration::from_secs(1));
            print!(". ");
            io::stdout().flush().unwrap();
        }
        std::thread::sleep(Duration::from_secs(1));
        limpiar_consola();
        self.dia += 1;
        if self.distancia_al_destino != 0 {
            self.distancia_al_destino -= 1;
        }
        self.comer();
    }

    pub fn consultar_destino(&self) {
        limpiar_consola();
        println!("===DESTINO MISION===");
        println!("-Dia de llegada:             {}", self.dia + self.distancia_al_destino);
        println!("-Dias restantes para llegar: {}", self.distancia_al_destino);
        enter_para_continuar();
    }

    pub fn ver_estado(&mut self) {
        limpiar_consola();
        println!("===ESTADO DE LA NAVE===");
        println!("-Escudos:        {}", self.escudos);
        println!("-Combustible:    {}", self.combustible);
        println!("-Alimento:       {}", self.alimento);
        println!("-Metal:          {}", self.metal);
        println!("-Integridad:     {}", self.integridad);
        println!("-Estado general: {}\n", self.estado_general);

        match self.tripulantes.ingeniero.estado {
            EstadoTripulante::Ocupado => {
                println!("-El ingeniero está reparando");
                enter_para_continuar();
                return
            }
            EstadoTripulante::Activo => {
                println!("1. Reparar nave, 50 de metal (2 días, hay ingeniero)");
            }
            EstadoTripulante::Incapacitado => {
                println!("1. Reparar nave, 75 de metal (5 días, no hay ingeniero)")
            }
        }
        println!("0. Salir");

        let mut input = String::new();
        
        io::stdin()
            .read_line(&mut input)
            .expect("Fallo al leer");

        let input_fixed: u32 = match input.trim().parse() {
            Err(_) => {
                println!("- Solo se aceptan números");
                enter_para_continuar();
                return;
            }
            Ok(v) => v
        };

        match input_fixed {
            0 => {limpiar_consola(); return}
            1 => {
                if self.tripulantes.ingeniero.estado == EstadoTripulante::Ocupado {
                    println!("-El ingeniero ya está reparando");
                    enter_para_continuar();
                    limpiar_consola();
                    return;
                }
                let (dia, metal) = if self.tripulantes.ingeniero.estado == EstadoTripulante::Incapacitado {
                    (5, 75)
                } else {
                    (2, 50)
                };
                if metal > self.metal {
                    println!("-No tienes metal suficiente para reparar");
                    enter_para_continuar();
                    return;
                }
                self.metal -= metal;
                self.añadir_tarea(Tarea::Reparar { dia: dia + self.dia });
            }
            _ => {
                println!("Opción no valida");
                enter_para_continuar();
                limpiar_consola();
                return
            }
        }
    }

    pub fn añadir_tarea(&mut self, tarea: Tarea) {
        self.lista_tareas.push(tarea);
    }

    pub fn informe_mision(&self) {
        limpiar_consola();
        println!("===Informe Mision===");
        self.mision_info.leer();
        enter_para_continuar();
    }

    pub fn ver_tripulacion(&mut self) {
        limpiar_consola();
        println!("===TRIPULACION===");
        let mut input = String::new();
        
        println!("{}. {}", self.tripulantes.medico.id, self.tripulantes.medico.nombre);
        println!("{}. {}", self.tripulantes.ingeniero.id, self.tripulantes.ingeniero.nombre);
        println!("{}. {}", self.tripulantes.capitan.id, self.tripulantes.capitan.nombre);

        println!("\n0. Salir");
        println!("Escribe su id para ver al tripulante");

        io::stdin()
            .read_line(&mut input)
            .expect("Fallo al leer");

        let input_fixed: u32 = match input.trim().parse() {
            Err(_) => {
                println!("- Solo se aceptan números");
                enter_para_continuar();
                return;
            }
            Ok(v) => v
        };

        limpiar_consola();
        let mut input = String::new();
        let tarea: Option<Tarea>;
        let tripulante = match input_fixed {
            1 => &self.tripulantes.medico,
            2 => &self.tripulantes.ingeniero,
            3 => &self.tripulantes.capitan,
            _ => {
                println!("-No se encontró tripulante");
                enter_para_continuar();
                return;
            }
        };

        println!("==={}===", tripulante.nombre.to_uppercase());
        println!("-{}", tripulante.rol);
        println!("-{}", tripulante.estado);
        println!("Curar un tripulante lo incapacita por el tiempo que tome en ser curado");
        println!("Solo puedes curar a un tripulante a la vez");

        let tiempo_curación: u32;
        match self.tripulantes.medico.estado {
            EstadoTripulante::Activo => {
                println!("\n1. Curar (2 días, hay médico)");
                tiempo_curación = 2;
            },
            EstadoTripulante::Incapacitado => {
                println!("\n1. Curar (5 días, no hay médico)");
                tiempo_curación = 5;
            },
            EstadoTripulante::Ocupado => {
                println!("\n1. Curar (5 días, no hay médico)");
                tiempo_curación = 5;
            }
        }
        println!("0. Salir");

        io::stdin()
            .read_line(&mut input)
            .expect("Fallo al leer");

        let input_fixed: u32 = match input.trim().parse() {
            Err(_) => {
                println!("- Solo se aceptan números");
                enter_para_continuar();
                return;
            }
            Ok(v) => v
        };

        match input_fixed {
            0 => {limpiar_consola(); return;}
            1 => {
                if tripulante.estado == EstadoTripulante::Activo {
                    println!("El tripulante no puede ser curado (estado activo)");
                    enter_para_continuar();
                    limpiar_consola();
                    return;
                }
                for entrada in self.lista_tareas.clone() {
                    let Tarea::Curar {nombre, ..} = entrada else {
                        continue
                    };
                    if nombre == tripulante.nombre {
                        println!("-No se puede curar a un tripulante siendo curado");
                        enter_para_continuar();
                        return;
                    }
                }

                let dia_objetivo = self.dia + tiempo_curación;
                tarea = Some(Tarea::Curar {
                    nombre: tripulante.nombre.clone(),
                    dia: dia_objetivo
                });
                println!("-El tripulante {} será curado el día {}", tripulante.nombre, dia_objetivo);
                match tripulante.id {
                    1 => self.tripulantes.medico.estado = EstadoTripulante::Incapacitado,
                    2 => self.tripulantes.ingeniero.estado = EstadoTripulante::Incapacitado,
                    3 => self.tripulantes.capitan.estado = EstadoTripulante::Incapacitado,
                    _ => panic!()
                }
                enter_para_continuar();
                limpiar_consola();
            }
            _ => {
                println!("-Escribe una opción válida");
                return;
            }
        }
        
        if let Some(t) = tarea {
            self.añadir_tarea(t);
        }
        println!("-No se encontró al tripulante");
        enter_para_continuar();
        limpiar_consola();
        return
    }
}

impl std::fmt::Display for Estado {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Estado::Bueno => write!(f, "Bueno"),
            Estado::Medio => write!(f, "Medio"),
            Estado::Malo => write!(f, "Malo"),
        }
    }
}

impl std::fmt::Display for Escudo {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Escudo::Operativo => write!(f, "Operativos"),
            Escudo::Desactivado => write!(f, "Desactivados"),
        }
    }
}