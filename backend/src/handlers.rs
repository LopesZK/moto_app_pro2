use axum::{
    Json,
    response::IntoResponse,
    extract::Path
};

use serde::{
    Deserialize,
    Serialize
};

use serde_json::json;

use mysql::prelude::*;

use crate::db::get_conn;

// ================= LOGIN =================

#[derive(Deserialize)]
pub struct Login {

    pub cpf: String,

    pub senha: String,
}

#[derive(Serialize)]
pub struct LoginResponse {

    pub status: String,

    pub id: Option<i32>,

    pub nome: Option<String>,

    pub tipo: Option<String>,
}

pub async fn login(
    Json(payload): Json<Login>
) -> impl IntoResponse {

    let mut conn = match get_conn() {

        Ok(c) => c,

        Err(_) => {

            return Json(LoginResponse {

                status: "erro".into(),

                id: None,

                nome: None,

                tipo: None,
            });
        }
    };

    let result: Option<(i32, String, String)> = conn.exec_first(

        "SELECT id, nome, tipo
         FROM usuarios
         WHERE cpf = ? AND senha = ?",

        (
            payload.cpf,
            payload.senha
        )

    ).unwrap();

    match result {

        Some((id, nome, tipo)) => {

            Json(LoginResponse {

                status: "ok".into(),

                id: Some(id),

                nome: Some(nome),

                tipo: Some(tipo),
            })
        }

        None => {

            Json(LoginResponse {

                status: "erro".into(),

                id: None,

                nome: None,

                tipo: None,
            })
        }
    }
}

// ================= CADASTRO =================

#[derive(Deserialize)]
pub struct Cadastro {

    pub nome: String,

    pub cpf: String,

    pub senha: String,

    pub tipo: String,
}

#[derive(Serialize)]
pub struct ApiResponse {

    pub status: String,

    pub msg: String,
}

pub async fn cadastro(
    Json(payload): Json<Cadastro>
) -> impl IntoResponse {

    let mut conn = match get_conn() {

        Ok(c) => c,

        Err(_) => {

            return Json(ApiResponse {

                status: "erro".into(),

                msg: "Erro conexão DB".into(),
            });
        }
    };

    let res = conn.exec_drop(

        "INSERT INTO usuarios
        (nome, cpf, idade, tipo, senha)

        VALUES (?, ?, ?, ?, ?)",

        (
            payload.nome,
            payload.cpf,
            18,
            payload.tipo,
            payload.senha
        )
    );

    match res {

        Ok(_) => {

            Json(ApiResponse {

                status: "ok".into(),

                msg: "Cadastro realizado".into(),
            })
        }

        Err(e) => {

            Json(ApiResponse {

                status: "erro".into(),

                msg: format!("{}", e),
            })
        }
    }
}

// ================= MOTOS =================

#[derive(Serialize)]
pub struct Moto {

    pub id: i32,

    pub nome: String,

    pub ano: i32,

    pub km: i32,

    pub preco: f64,

    pub imagem: String,
}

pub async fn buscar_motos()
-> Json<Vec<Moto>> {

    let mut conn =
        get_conn().unwrap();

    let motos = conn.query_map(

        "SELECT id, nome, ano, km, preco, imagem
         FROM motos",

        |(id, nome, ano, km, preco, imagem)| {

            Moto {

                id,

                nome,

                ano,

                km,

                preco,

                imagem,
            }
        }

    ).unwrap();

    Json(motos)
}

// ================= NOVA BUSCA =================

#[derive(Deserialize)]
pub struct NovaBusca {

    pub usuario_id: i32,

    pub moto_id: i32,
}

// ================= HISTORICO =================

#[derive(Serialize)]
pub struct Historico {

    pub id: i32,

    pub nome: String,

    pub preco: f64,

    pub imagem: String,

    pub criado_em: String,
}

// ================= SALVAR BUSCA =================

pub async fn salvar_busca(
    Json(payload): Json<NovaBusca>
) -> impl IntoResponse {

    let mut conn =
        get_conn().unwrap();

    let res = conn.exec_drop(

        "INSERT INTO buscas
        (usuario_id, moto_id)

        VALUES (?, ?)",

        (
            payload.usuario_id,
            payload.moto_id
        )
    );

    match res {

        Ok(_) => {

            Json(ApiResponse {

                status:"ok".into(),

                msg:"Busca salva".into(),
            })
        }

        Err(e) => {

            Json(ApiResponse {

                status:"erro".into(),

                msg: format!("{}", e),
            })
        }
    }
}

// ================= LISTAR HISTORICO =================

pub async fn historico()
-> Json<Vec<Historico>> {

    let mut conn =
        get_conn().unwrap();

    let historico = conn.query_map(

        "SELECT
            buscas.id,
            motos.nome,
            motos.preco,
            motos.imagem,

            DATE_FORMAT(
                buscas.criado_em,
                '%d/%m/%Y %H:%i'
            )

        FROM buscas

        INNER JOIN motos
        ON buscas.moto_id = motos.id

        ORDER BY buscas.id DESC",

        |(id, nome, preco, imagem, criado_em): (
            i32,
            String,
            f64,
            String,
            String
        )| {

            Historico {

                id,

                nome,

                preco,

                imagem,

                criado_em,
            }
        }

    ).unwrap();

    Json(historico)
}

// ================= DELETE HISTORICO =================

pub async fn deletar_historico(

    Path(id): Path<i32>

) -> Json<serde_json::Value> {

    let mut conn = match get_conn() {

        Ok(c) => c,

        Err(_) => {

            return Json(json!({

                "status":"erro"
            }));
        }
    };

    let _ = conn.exec_drop(

        "DELETE FROM buscas WHERE id = ?",

        (id,)
    );

    Json(json!({

        "status":"ok"
    }))
}