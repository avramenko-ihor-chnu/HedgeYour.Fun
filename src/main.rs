use axum::{
    Form, Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[derive(Deserialize)]
struct SubscribeForm {
    email: String,
}

#[derive(Clone)]
struct AppState {
    subscribers: Arc<Mutex<String>>,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        subscribers: Arc::new(Mutex::new(String::new())),
    };

    let app = Router::new()
        .route("/", get(root))
        .route("/subscribe", post(subscribe))
        .route("/string", get(get_string))
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn subscribe(
    State(state): State<AppState>,
    Form(form): Form<SubscribeForm>,
) -> impl IntoResponse {
    let mut subscribers = state.subscribers.lock().unwrap();
    subscribers.push_str(&format!("{}\n", form.email));

    Html(
        r#"
    <div id="subscription-result" class="success-message">
        <h3>🎉 Thanks for joining us!</h3>
        <p>We'll keep you updated with all the fun stuff!</p>
    </div>
    "#,
    )
}

async fn get_string(State(state): State<AppState>) -> impl IntoResponse {
    let subscribers = state.subscribers.lock().unwrap();
    if subscribers.is_empty() {
        (StatusCode::OK, "No subscribers yet".to_string())
    } else {
        (StatusCode::OK, subscribers.clone())
    }
}
