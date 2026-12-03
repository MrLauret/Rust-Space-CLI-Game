use crate::{models::{evento::Evento, informes::Informe, nave::{Estado as NaveEstado, Nave, Posicionamiento}, planeta::Recurso, tripulante::Estado}, utils::consola::{enter_para_continuar, limpiar_consola}};
use crate::models::planeta::Planeta;
use crate::utils::consola;
use std::{io::{self, Write}, time::Duration};
use serde::{Serialize, Deserialize};

const COMBUSTIBLE_POR_DIA: u32 = 10;
const MENU_TEXT: &str =
"3. Ver informe nave
4. Ver tripulación
5. Consultar destino
6. Consultar planetas
7. Informe de la misión
8. Guardar partida
9. Cargar partida
0. Salir
";

#[derive(Serialize, Deserialize, Debug)]
pub struct GameState {
    pub nave: Nave,
    pub planetas: Vec<Planeta>,
}

impl GameState {
    pub fn new() -> GameState {
        GameState {
            nave: Nave::new(),
            planetas: Planeta::start(),
        }
    }

    pub fn start(&mut self) {
        loop {
            consola::limpiar_consola();
            println!("===== MISSION CONTROL =====\n");
            println!("Dia {}", self.nave.dia);
            if self.check_muerte() {
                break;
            }
            for notificacion in self.nave.notificaciones.drain(..) {
                println!("{notificacion}");
            }
            println!("1. Dormir");
            if self.nave.posicionamiento == Posicionamiento::Orbita {
                println!("2. Aterrizar (5 combustible)");
            } else if self.nave.posicionamiento == Posicionamiento::Tierra {
                println!("2. Entrar en órbita (5 combustible)");
            } else {
                println!("2. No disponible (No estás en órbita ni en tierra)");
            }
            print!("{MENU_TEXT}");
            
            let mut input = String::new();
            
            io::stdin()
                .read_line(&mut input)
                .expect("Fallo al leer");

            let input_sano: u32 = match input.trim().parse() {
                Ok(i) => i,
                Err(_) => {
                    println!("-Escribe un número válido-");
                    consola::enter_para_continuar();
                    continue;
                }
            };

            match input_sano {
                0 => {println!("===Mision Cancelada==="); break}
                1 => {self.dormir()}
                2 => {self.nave.cambiar_posicionamiento()}
                3 => {self.nave.ver_estado()}
                4 => {self.nave.ver_tripulacion()}
                5 => {self.nave.consultar_destino()}
                6 => {self.ver_planetas()}
                7 => {self.nave.informe_mision()}
                8 => {self.guardar_datos()}
                9 => {self.cargar_into()}
                _ => {
                    println!("-Escribe un número válido-");
                    consola::enter_para_continuar();
                    continue
                }
            }
        }
    }

    fn check_muerte(&self) -> bool {
        if self.nave.dias_sin_comer == 3 {
            println!("LOS TRIPULANTES MURIERON POR FALTA DE ALIMENTO");
            println!("La misión duró {} días", self.nave.dia);
            enter_para_continuar();
            return true
        }
        if self.nave.estado_general == NaveEstado::Destruida {
            println!("TU NAVE A EXPLOTADO");
            println!("La misión duró {} días", self.nave.dia);
            enter_para_continuar();
            return true
        }

        false
    }

    fn ver_planetas(&mut self) {
        loop {
            limpiar_consola();
            println!("===PLANETAS DISPONIBLES===");
            let mut counter = 0;
            for planeta in &mut self.planetas {
                counter += 1;
                if planeta.id == 0 {planeta.id = counter}
                println!("-{counter}. Distancia: {} días", planeta.distancia)
            };
            println!("\n-Escoge la id del planeta para revisarlo");
            println!("0. Salir");

            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Fallo al leer");

            let input_sano: u32 = match input.trim().parse() {
                Ok(i) => i,
                Err(_) => {
                    println!("-Escribe un número válido-");
                    enter_para_continuar();
                    continue;
                }
            };

            match input_sano {
                0 => {limpiar_consola(); return;}
                _ => {}
            };

            let Some(planeta) = self.planetas.iter_mut().find(|p| p.id == input_sano) else {
                println!("-Planeta no encontrado");
                enter_para_continuar();
                return;
            };

            let mut input = String::new();
            limpiar_consola();
            println!("=== PLANETA {} ===", planeta.id);
            println!("-Atmosfera:   {}", planeta.atmosfera);
            println!("-Radiacion:   {}", planeta.radiación);
            println!("-Temperatura: {}", planeta.temperatura);
            println!("-Distancia:   {} días", planeta.distancia);
            println!("-Recursos detectados:");
            for recurso in &planeta.recursos {
                println!("  -{}", recurso)
            }
            println!("-Riesgo calculado:   {}\n", planeta.riesgo);
            println!("-Combustible requerido para el viaje: {}\n", planeta.distancia * COMBUSTIBLE_POR_DIA);

            if self.nave.tripulantes.capitan.estado == Estado::Incapacitado {
                println!("-El capitan está incapacitado, necesita recuperarse para viajar");
                enter_para_continuar();
                return;
            }
            println!("1. Escoger destino");
            println!("0. Salir");

            io::stdin()
                .read_line(&mut input)
                .expect("Fallo al leer");

            let input_sano: u32 = match input.trim().parse() {
                Ok(i) => i,
                Err(_) => {
                    println!("-Escribe un número válido-");
                    enter_para_continuar();
                    limpiar_consola();
                    return;
                }
            };

            match input_sano {
                0 => {continue;}
                1 => {
                    if planeta.id == self.nave.id_destino {
                        println!("-No puedes seleccionar el mismo destino 2 veces seguidas");
                        enter_para_continuar();
                        return;
                    }
                    if self.nave.posicionamiento == Posicionamiento::Tierra {
                        println!("-No puedes cambiar destino si no estás en el espacio");
                        enter_para_continuar();
                        return;
                    }
                    if self.nave.combustible < planeta.distancia * COMBUSTIBLE_POR_DIA {
                        println!("-No tienes suficiente combustible para viajar a este planeta");
                        enter_para_continuar();
                        return;
                    }
                    if self.nave.id_destino != 0 {
                        planeta.saqueado = false;
                    }
                    self.nave.id_destino = planeta.id;
                    self.nave.distancia_al_destino = planeta.distancia;
                    self.nave.posicionamiento = Posicionamiento::Espacio;
                    self.nave.mision_info.entrada(
                        format!("Planeta {} escogido como destino", planeta.id),
                        self.nave.dia);
                    println!("Planeta {} escogido como destino, llegará el día {}", planeta.id, self.nave.dia + planeta.distancia);
                    enter_para_continuar();
                    return;
                }
                _ => {println!("-Escoge una opción válida"); enter_para_continuar(); continue;}
            }
            
        }
    }

    pub fn dormir(&mut self) {
        limpiar_consola();
        print!("Durmiendo\n");
        io::stdout().flush().unwrap();
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(500));
            print!(". ");
            io::stdout().flush().unwrap();
        }
        std::thread::sleep(Duration::from_millis(250));
        limpiar_consola();
        self.nave.comer();
        self.nave.dia += 1;
        self.nave.proceso_tareas();
        if self.nave.id_destino == 0 {
            return;
        }
        let destino = self.planetas.iter_mut().find(|r| r.id == self.nave.id_destino).unwrap();
        if self.nave.distancia_al_destino > 0 {
            self.nave.distancia_al_destino -= 1;
            self.nave.combustible -= COMBUSTIBLE_POR_DIA;
        }
        if self.nave.posicionamiento == Posicionamiento::Espacio && self.nave.distancia_al_destino == 0 {
            self.nave.distancia_al_destino = 0;
            self.nave.mision_info.entrada(
                format!("Llegaste a la orbita del planeta {}", destino.id),
                self.nave.dia);
            self.nave.posicionamiento = Posicionamiento::Orbita;
            self.nave.notificaciones.push(format!("Llegaste a la orbita del planeta {}", destino.id));
        }
        if self.nave.distancia_al_destino == 0 && self.nave.posicionamiento == Posicionamiento::Tierra && !destino.saqueado {
            for recurso in destino.recursos.iter() {
                match recurso {
                    Recurso::Alimento => {
                        let found = rand::random_range(50..100);
                        self.nave.alimento += found;
                        self.nave.notificaciones.push(format!("Encontraste {} de alimento", found));
                    }
                    Recurso::Combustible => {
                        let found = rand::random_range(30..60);
                        self.nave.combustible += found;
                        self.nave.notificaciones.push(format!("Encontraste {} de combustible", found));
                    }
                    Recurso::Minerales => {
                        let found = rand::random_range(20..40);
                        self.nave.metal += found;
                        self.nave.notificaciones.push(format!("Encontraste {} de metal", found));
                    }
                }
            }
            destino.saqueado = true;
        }
        let evento_rng = match Evento::random(destino.riesgo) {
            Some(v) => v,
            None => {return;}
        };
        self.nave.evento(evento_rng);
    }
}