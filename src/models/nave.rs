use crate::models::evento::Evento;
use crate::models::tripulante::{Tripulacion};
use crate::models::tripulante::Estado::{self as EstadoTripulante};
use crate::models::informes::{Informe, MisionInfo};
use crate::utils::consola::{enter_para_continuar, limpiar_consola};
use serde::{Serialize, Deserialize};
use std::{io};
use core::ops::Range;

const RANGO_HAMBRE_TRIPULANTES: Range<u32> = 15..30;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum Posicionamiento {
    Orbita,
    Tierra,
    Espacio
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum Estado {
    Bueno,
    Medio,
    Malo,
    Destruida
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
    pub combustible: u32,
    pub metal: u32,
    pub alimento: u32,
    pub dias_sin_comer: u32,
    pub escudos: Escudo,
    pub distancia_al_destino: u32,
    pub posicionamiento: Posicionamiento,
    pub id_destino: u32,
    pub tripulantes: Tripulacion,
    pub estado_general: Estado,
    pub dia: u32,
    pub lista_tareas: Vec<Tarea>,
    pub mision_info: MisionInfo,
    pub notificaciones: Vec<String>
}

impl Nave {
    pub fn new() -> Nave {
        Nave {
            combustible: 100,
            metal: 0,
            alimento: 100,
            dias_sin_comer: 0,
            escudos: Escudo::Operativo,
            distancia_al_destino: 0,
            posicionamiento: Posicionamiento::Espacio,
            id_destino: 0,
            tripulantes: Tripulacion::comienzo_tripulacion(),
            estado_general: Estado::Bueno,
            dia: 1,
            lista_tareas: Vec::new(),
            mision_info: MisionInfo::new(),
            notificaciones: Vec::new()
        }
    }

    pub fn cambiar_posicionamiento(&mut self) {
        if self.combustible < 5 {
            self.notificaciones.push("-No tienes suficiente combustible para cambiar posicionamiento".to_string());
            return;
        }
        match self.posicionamiento {
            Posicionamiento::Orbita => {
                self.posicionamiento = Posicionamiento::Tierra;
                self.mision_info.entrada("Aterrizaje realizado".to_string(), self.dia);
            },
            Posicionamiento::Tierra => {
                self.posicionamiento = Posicionamiento::Orbita;
                self.mision_info.entrada("Cambio de posicionamiento".to_string(), self.dia);
            },
            Posicionamiento::Espacio => {return}
        }
        self.combustible -= 5;
    }

    pub fn proceso_tareas(&mut self) {
        for tarea in self.lista_tareas.clone() {
            match tarea {
                Tarea::Curar {nombre, dia} => {
                    if dia == self.dia {
                        self.notificaciones.push(format!("El tripulante {} ha sido curado", nombre));
                        match nombre.as_str() {
                            "Médico Medicalez" => self.tripulantes.medico.estado = EstadoTripulante::Activo,
                            "John I. Gieneria" => self.tripulantes.ingeniero.estado = EstadoTripulante::Activo,
                            "Doctor Zomboss" => self.tripulantes.capitan.estado = EstadoTripulante::Activo,
                            _ => {}
                        }
                        self.mision_info.entrada(format!("El tripulante {} ha sido curado", nombre), self.dia);
                    }
                },
                Tarea::Reparar {dia} => {
                    if dia == self.dia {
                        self.notificaciones.push("La nave ha sido reparada".to_string());
                        self.estado_general = Estado::Bueno;
                        self.mision_info.entrada("La nave ha sido reparada".to_string(), self.dia);
                        self.tripulantes.ingeniero.estado = EstadoTripulante::Activo;
                    }
                }
            }
        }
    }

    pub fn evento(&mut self, evento: Evento) {
        let mut paso_algo = false;
        if self.posicionamiento == Posicionamiento::Orbita && evento == Evento::ChoqueAsteroide {
            paso_algo = true;
            self.notificaciones.push("Un asteroide golpeó tu nave".to_string());
            self.mision_info.entrada("Asteroide golpeó la nave".to_string(), self.dia);
        }
        if self.posicionamiento == Posicionamiento::Tierra && evento == Evento::Tormenta {
            paso_algo = true;
            self.notificaciones.push("Una tormenta golpeó tu nave".to_string());
            self.mision_info.entrada("Tormeta golpeó la nave".to_string(), self.dia);
        }
        if self.posicionamiento == Posicionamiento::Tierra && evento == Evento::AtaqueAlien {
            paso_algo = true;
            self.notificaciones.push("Un grupo alienigena atacó a tu nave".to_string());
            self.mision_info.entrada("Grupo alienigena atacó a la nave".to_string(), self.dia);
        }
        if paso_algo {
            let daño_trip = rand::random_range(0..=6);
            self.estado_general = match self.estado_general {
                Estado::Bueno => Estado::Medio,
                Estado::Medio => Estado::Malo,
                Estado::Malo => Estado::Destruida,
                Estado::Destruida => {Estado::Destruida}
            };
            match daño_trip {
                1 => {
                    self.notificaciones.push("El médico fué incapacitado".to_string());
                    self.tripulantes.medico.estado = EstadoTripulante::Incapacitado;
                    self.mision_info.entrada(format!("El médico fué incapacitado"), self.dia);
                }
                2 => {
                    self.notificaciones.push("El ingeniero fué incapacitado".to_string());
                    self.tripulantes.ingeniero.estado = EstadoTripulante::Incapacitado;
                    self.mision_info.entrada(format!("El ingeniero fué incapacitado"), self.dia);
                }
                3 => {
                    self.notificaciones.push("El capitán fué incapacitado".to_string());
                    self.tripulantes.capitan.estado = EstadoTripulante::Incapacitado;
                    self.mision_info.entrada(format!("El capitán fué incapacitado"), self.dia);
                }
                _ => {}
            }
            self.notificaciones.push(format!("El estado de tu nave bajó a {}", self.estado_general));
            self.mision_info.entrada(format!("El estado de tu nave bajó a {}", self.estado_general), self.dia);   
        }
    }

    pub fn comer(&mut self) {
        if self.alimento == 0 {
            self.dias_sin_comer += 1;
            return;
        }
        let hambre_tripulantes = rand::random_range(RANGO_HAMBRE_TRIPULANTES);
        if self.alimento < hambre_tripulantes {
            self.alimento = 0;
            self.dias_sin_comer = 0
        } else {
            self.alimento -= hambre_tripulantes;
            self.dias_sin_comer = 0
        }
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
                let metal_base = match self.estado_general {
                    Estado::Bueno => 50,
                    Estado::Medio => 75,
                    Estado::Malo => 100,
                    Estado::Destruida => 9999
                };
                if self.tripulantes.ingeniero.estado == EstadoTripulante::Ocupado {
                    println!("-El ingeniero ya está reparando");
                    enter_para_continuar();
                    limpiar_consola();
                    return;
                }
                let (dia, metal) = if self.tripulantes.ingeniero.estado == EstadoTripulante::Incapacitado {
                    (5, metal_base)
                } else {
                    (2, metal_base * 1.25 as u32)
                };
                if metal > self.metal {
                    println!("-No tienes metal suficiente para reparar");
                    enter_para_continuar();
                    return;
                }
                self.metal -= metal;
                self.tripulantes.ingeniero.estado = EstadoTripulante::Ocupado;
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
            Estado::Destruida => write!(f, "Destruida")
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