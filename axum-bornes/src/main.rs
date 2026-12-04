use std::sync::{Arc, RwLock};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct Borne {
    id: u32,
    nom: String,
    ville: String,
    puissance_kw: u32,
}

#[derive(Deserialize)]
struct Filtre {
    ville: Option<String>,
}

type Etat = Arc<RwLock<Vec<Borne>>>;

#[tokio::main]
async fn main() {
    let etat: Etat = Arc::new(RwLock::new(vec![Borne {
        id: 1,
        nom: "Paris Bastille".into(),
        ville: "Paris".into(),
        puissance_kw: 150,
    }]));

    let app = Router::new()
        .route("/", get(|| async { "Bonjour, la mobilité électrique !" }))
        .route("/bornes", get(lister).post(creer))
        .route("/bornes/{id}", get(afficher))
        .with_state(etat);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("⚡ Serveur sur http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// Query<T> : désérialise ?ville=Paris
async fn lister(State(etat): State<Etat>, Query(filtre): Query<Filtre>) -> Json<Vec<Borne>> {
    let bornes = etat.read().unwrap();
    let resultat = bornes
        .iter()
        .filter(|b| filtre.ville.as_ref().is_none_or(|v| &b.ville == v))
        .cloned()
        .collect();
    Json(resultat)
}

// Path<T> : extrait {id} de l'URL
async fn afficher(
    State(etat): State<Etat>,
    Path(id): Path<u32>,
) -> Result<Json<Borne>, StatusCode> {
    let bornes = etat.read().unwrap();
    bornes
        .iter()
        .find(|b| b.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

// Json<T> : le corps de la requête, toujours en dernier
async fn creer(State(etat): State<Etat>, Json(borne): Json<Borne>) -> (StatusCode, Json<Borne>) {
    etat.write().unwrap().push(borne.clone());
    (StatusCode::CREATED, Json(borne))
}
