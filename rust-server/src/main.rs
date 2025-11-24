// axum에서 필요한 타입들 가져오기
use axum::{
    routing::get,  // GET 라우트 만들 때 사용
    Router,        // 라우터(라우트 묶음)
    Json,          // JSON 응답 타입
};

// JSON 직렬화(Serialize)를 위해 필요
use serde::Serialize;

// 서버가 바인딩될 주소 타입
use std::net::SocketAddr;

// 최신 Axum 0.7 방식에서는 TcpListener + serve 조합 사용
use tokio::net::TcpListener;

//
// -------------------------
// JSON으로 보낼 응답 타입 정의
// -------------------------
// Serialize: struct → JSON으로 변환 가능하게 함
//
#[derive(Serialize)]
struct HelloResponse {
    message: String,
    author: String,
}

//
// -------------------------
// 메인 함수 (비동기)
// -------------------------
// #[tokio::main] → Tokio 런타임 생성 (Axum은 비동기 기반)
//
#[tokio::main]
async fn main() {
    //
    // -------------------------
    // 1) 라우터 정의
    // -------------------------
    // - GET /  → root 핸들러 실행
    // - GET /hello → hello_json 핸들러 실행
    //
    let app = Router::new()
        .route("/", get(root))
        .route("/hello", get(hello_json));

    //
    // -------------------------
    // 2) 서버 바인딩할 주소 지정
    // -------------------------
    // 127.0.0.1:3000 (localhost)
    //
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("서버 실행 중: http://{}", addr);

    //
    // -------------------------
    // 3) TCP 리스너 생성
    // -------------------------
    // - 지정된 주소로 바인딩
    // - 실패하면 unwrap() 때문에 프로그램 종료
    //
    let listener = TcpListener::bind(addr).await.unwrap();

    //
    // -------------------------
    // 4) 서버 실행
    // -------------------------
    // axum::serve(listener, app)
    // - listener로 들어오는 TCP 연결을 받음
    // - 요청이 들어오면 app(라우터)에 전달함
    //
    axum::serve(listener, app)
        .await
        .unwrap();
}

//
// -------------------------
// GET /
// -------------------------
// 단순 문자열 스트링을 반환하는 핸들러
// &'static str → 프로그램 전체에서 살아있는 문자열 리터럴
//
async fn root() -> &'static str {
    "Hello from Rust server!"
}

//
// -------------------------
// GET /hello
// -------------------------
// JSON 응답 보내기
// 반환 타입: Json<HelloResponse>
// Json() 으로 감싸면 자동으로 JSON 변환됨
//
async fn hello_json() -> Json<HelloResponse> {
    let res = HelloResponse {
        message: "안녕, 이건 JSON 응답이야".to_string(),
        author: "jaehun".to_string(),
    };

    // Json(res) → 응답을 JSON으로 직렬화(Serialize)
    Json(res)
}
