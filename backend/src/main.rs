// ================= IMPORTS =================

mod db;
mod handlers;

use axum::{
    routing::{
        get,
        post,
        delete
    },
    Router
};

use tower_http::cors::CorsLayer;

use handlers::{

    login,
    cadastro,
    buscar_motos,
    salvar_busca,
    historico,
    deletar_historico
};

// ================= MAIN =================

#[tokio::main]

async fn main() {

    // ================= ROTAS =================

    let app = Router::new()

        // LOGIN

        .route(
            "/login",
            post(login)
        )

        // CADASTRO

        .route(
            "/cadastro",
            post(cadastro)
        )

        // MOTOS

        .route(
            "/motos",
            get(buscar_motos)
        )

        // SALVAR BUSCA

        .route(
            "/salvar_busca",
            post(salvar_busca)
        )

        // HISTORICO

        .route(
            "/historico",
            get(historico)
        )

        // DELETE HISTORICO

        .route(
            "/deletar_historico/:id",
            delete(deletar_historico)
        )

        // CORS

        .layer(
            CorsLayer::permissive()
        );

    // ================= SERVIDOR =================

    let listener = tokio::net::TcpListener::bind(

        "0.0.0.0:3000"

    )
    .await
    .unwrap();

    println!(

        "Servidor rodando na porta 3000"

    );

    axum::serve(

        listener,
        app

    )
    .await
    .unwrap();
}