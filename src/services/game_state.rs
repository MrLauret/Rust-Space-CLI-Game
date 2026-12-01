use crate::{models::{informes::Informe, nave::Nave}, utils::consola::{enter_para_continuar, limpiar_consola}};
use crate::models::planeta::Planeta;
use crate::utils::consola;
use std::{io};
use serde::{Serialize, Deserialize};

const MENU_TEXT: &str =
"
1. Ver informe nave
2. Ver tripulación
3. Consultar destino
4. Consultar planetas
5. Informe de la misión
6. Guardar partida
7. Cargar partida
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

    pub fn ver_planetas(&mut self) {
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

            let Some(planeta) = self.planetas.iter().find(|p| p.id == input_sano) else {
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
                0 => {self.ver_planetas();}
                1 => {
                    self.nave.id_destino = planeta.id;
                    self.nave.distancia_al_destino = planeta.distancia;
                    self.nave.mision_info.entrada(
                        format!("Planeta {} escogido como destino", planeta.id),
                        self.nave.dia);
                    println!("Planeta {} escogido como destino, llegará el día {}", planeta.id, self.nave.dia + planeta.distancia);
                    enter_para_continuar();
                    return;
                }
                _ => {println!("-Escoge una opción válida"); enter_para_continuar(); self.ver_planetas();}
            }
            
        }
    }

    pub fn start(&mut self) {
        consola::limpiar_consola();
        loop {
            println!("===== MISSION CONTROL =====\n");
            println!("Dia {}", self.nave.dia);
            println!("{MENU_TEXT}");
            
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
                1 => {self.nave.ver_estado()}
                2 => {self.nave.ver_tripulacion();}
                4 => {self.ver_planetas();}
                5 => {self.nave.informe_mision();}
                6 => {self.guardar_datos();}
                7 => {self.cargar_into();}
                _ => {
                    println!("-Escribe un número válido-");
                    consola::enter_para_continuar();
                    continue
                }
            }
        }
    }


}