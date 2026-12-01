use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Entrada {
    pub fecha: u32,
    pub descripcion: String
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MisionInfo {
    pub informe: Vec<Entrada>
}

pub trait Informe {
    fn informe_mut(&mut self) -> &mut Vec<Entrada>;
    fn informe(&self) -> &Vec<Entrada>;

    fn entrada(&mut self, descripcion: String, dia: u32) {
        self.informe_mut().push(Entrada {
            fecha: dia,
            descripcion: descripcion }
        );
    }

    fn leer(&self) {
        for entrada in self.informe() {
            println!("Día {}. {}", entrada.fecha, entrada.descripcion)
        }
    }
}
impl Informe for MisionInfo {
    fn informe_mut(&mut self) -> &mut Vec<Entrada> { &mut self.informe }
    fn informe(&self) -> &Vec<Entrada> { &self.informe }
}

impl MisionInfo {
    pub fn new() -> Self {
        MisionInfo { informe: Vec::new() }
    }
}
