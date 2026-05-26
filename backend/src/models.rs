use serde::Serialize;

#[derive(Serialize)]
pub struct Moto {

    pub nome: String,

    pub ano: i32,

    pub km: i32,

    pub preco: f64,

    pub imagem: String,
}