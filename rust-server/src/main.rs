use axum::{
    routing::get,
    Router,
    Json,
};
use serde::Serialize;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Serialize)]
struct HelloResponse {
    message: String,
    author: String,
}

#[tokio::main]
async fn main() {
    // 라우터 정의
    let app = Router::new()
        .route("/", get(root))
        .route("/hello", get(hello_json));

    // 리스너 생성
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("서버 실행 중: http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();

    // 서버 실행 (axum::serve 사용)
    axum::serve(listener, app)
        .await
        .unwrap();
}

async fn root() -> &'static str {
    "Hello from Rust server!"
}

async fn hello_json() -> Json<HelloResponse> {
    let res = HelloResponse {
        message: "안녕, 이건 JSON 응답이야".to_string(),
        author: "jaehun".to_string(),
    };

    Json(res)
}
