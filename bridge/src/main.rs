use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
};
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::CorsLayer;
use tracing::info;
use uuid::Uuid;

const DEFAULT_DATA_PATH: &str = "data/vivio_store.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Patient {
    id: String,
    full_name: String,
    age: u8,
    goal: String,
    sessions_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionRecord {
    id: String,
    patient_id: String,
    scene: String,
    difficulty: u8,
    status: String,
    sud_before: Option<u8>,
    sud_after: Option<u8>,
    notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoreData {
    patients: Vec<Patient>,
    sessions: Vec<SessionRecord>,
    tokens: HashMap<String, String>,
}

#[derive(Clone)]
struct AppState {
    data_path: PathBuf,
    store: Arc<RwLock<StoreData>>,
    tx: broadcast::Sender<String>,
}

#[derive(Debug, Deserialize)]
struct WsParams {
    role: Option<String>,
    #[serde(rename = "sessionId")]
    session_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    ws_subscribers: usize,
    patients: usize,
    sessions: usize,
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct LoginResponse {
    token: String,
    user: String,
    role: &'static str,
}

#[derive(Debug, Deserialize)]
struct PatientInput {
    full_name: String,
    age: u8,
    goal: String,
}

#[derive(Debug, Deserialize)]
struct SessionInput {
    patient_id: String,
    scene: String,
    difficulty: Option<u8>,
    status: Option<String>,
    sud_before: Option<u8>,
    sud_after: Option<u8>,
    notes: Option<Vec<String>>,
}

fn load_store(path: &PathBuf) -> StoreData {
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(parsed) = serde_json::from_str::<StoreData>(&raw) {
            return parsed;
        }
    }
    StoreData::default()
}

fn save_store(path: &PathBuf, data: &StoreData) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

fn seed_fixtures(path: &PathBuf) -> Result<StoreData, String> {
    let p1_id = "pat-1".to_string();
    let p2_id = "pat-2".to_string();
    let p3_id = "pat-3".to_string();

    let data = StoreData {
        patients: vec![
            Patient {
                id: p1_id.clone(),
                full_name: "Кетчупов Кирилл Евгеньевич".to_string(),
                age: 20,
                goal: "Страх высоты (мост)".to_string(),
                sessions_count: 3,
            },
            Patient {
                id: p2_id.clone(),
                full_name: "Смирнова Анна Дмитриевна".to_string(),
                age: 26,
                goal: "Клаустрофобия (замкнутое пространство)".to_string(),
                sessions_count: 2,
            },
            Patient {
                id: p3_id.clone(),
                full_name: "Шалахов Алексей Игоревич".to_string(),
                age: 24,
                goal: "Снижение тревожности (релаксация)".to_string(),
                sessions_count: 4,
            },
        ],
        sessions: vec![
            SessionRecord {
                id: "ses-1".to_string(),
                patient_id: p1_id,
                scene: "BridgeHeight".to_string(),
                difficulty: 5,
                status: "PLANNED".to_string(),
                sud_before: Some(7),
                sud_after: None,
                notes: vec!["Подготовка к экспозиции на высоте".to_string()],
            },
            SessionRecord {
                id: "ses-2".to_string(),
                patient_id: p2_id,
                scene: "ClosingRoom".to_string(),
                difficulty: 3,
                status: "COMPLETED".to_string(),
                sud_before: Some(8),
                sud_after: Some(4),
                notes: vec!["Успешная дыхательная практика на паузе".to_string()],
            },
            SessionRecord {
                id: "ses-3".to_string(),
                patient_id: p3_id,
                scene: "Beach_scene".to_string(),
                difficulty: 1,
                status: "COMPLETED".to_string(),
                sud_before: Some(5),
                sud_after: Some(2),
                notes: vec!["Стабильное расслабление, шум волн комфортен".to_string()],
            },
        ],
        tokens: HashMap::new(),
    };

    save_store(path, &data)?;
    Ok(data)
}

fn extract_bearer(headers: &HeaderMap) -> Option<String> {
    let val = headers.get("authorization")?.to_str().ok()?;
    let token = val.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

async fn require_token(headers: &HeaderMap, state: &AppState) -> Result<String, StatusCode> {
    let token = extract_bearer(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let store = state.store.read().await;
    store
        .tokens
        .get(&token)
        .cloned()
        .ok_or(StatusCode::UNAUTHORIZED)
}

async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let store = state.store.read().await;
    Json(HealthResponse {
        status: "ok",
        service: "vivio-bridge",
        version: env!("CARGO_PKG_VERSION"),
        ws_subscribers: state.tx.receiver_count(),
        patients: store.patients.len(),
        sessions: store.sessions.len(),
    })
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, Json<serde_json::Value>)> {
    if req.email.trim().is_empty() || req.password.trim().len() < 4 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Укажите email и пароль (минимум 4 символа)" })),
        ));
    }

    let token = Uuid::new_v4().to_string();
    let mut store = state.store.write().await;
    store.tokens.insert(token.clone(), req.email.clone());
    let _ = save_store(&state.data_path, &store);

    Ok(Json(LoginResponse {
        token,
        user: req.email,
        role: "THERAPIST",
    }))
}

async fn me(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user = require_token(&headers, &state).await?;
    Ok(Json(serde_json::json!({ "user": user, "role": "THERAPIST" })))
}

async fn logout(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Result<StatusCode, StatusCode> {
    let token = extract_bearer(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let mut store = state.store.write().await;
    store.tokens.remove(&token);
    let _ = save_store(&state.data_path, &store);
    Ok(StatusCode::NO_CONTENT)
}

async fn list_patients(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Patient>>, StatusCode> {
    require_token(&headers, &state).await?;
    let store = state.store.read().await;
    Ok(Json(store.patients.clone()))
}

async fn create_patient(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(input): Json<PatientInput>,
) -> Result<(StatusCode, Json<Patient>), StatusCode> {
    require_token(&headers, &state).await?;
    let patient = Patient {
        id: format!("pat-{}", Uuid::new_v4()),
        full_name: input.full_name,
        age: input.age,
        goal: input.goal,
        sessions_count: 0,
    };
    let mut store = state.store.write().await;
    store.patients.push(patient.clone());
    let _ = save_store(&state.data_path, &store);
    Ok((StatusCode::CREATED, Json(patient)))
}

async fn update_patient(
    headers: HeaderMap,
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(input): Json<PatientInput>,
) -> Result<Json<Patient>, StatusCode> {
    require_token(&headers, &state).await?;
    let mut store = state.store.write().await;
    let patient = store
        .patients
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    patient.full_name = input.full_name;
    patient.age = input.age;
    patient.goal = input.goal;
    let updated = patient.clone();
    let _ = save_store(&state.data_path, &store);
    Ok(Json(updated))
}

async fn delete_patient(
    headers: HeaderMap,
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<StatusCode, StatusCode> {
    require_token(&headers, &state).await?;
    let mut store = state.store.write().await;
    let before = store.patients.len();
    store.patients.retain(|p| p.id != id);
    if store.patients.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    let _ = save_store(&state.data_path, &store);
    Ok(StatusCode::NO_CONTENT)
}

async fn list_sessions(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<SessionRecord>>, StatusCode> {
    require_token(&headers, &state).await?;
    let store = state.store.read().await;
    Ok(Json(store.sessions.clone()))
}

async fn create_session(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(input): Json<SessionInput>,
) -> Result<(StatusCode, Json<SessionRecord>), StatusCode> {
    require_token(&headers, &state).await?;
    let record = SessionRecord {
        id: format!("ses-{}", Uuid::new_v4()),
        patient_id: input.patient_id,
        scene: input.scene,
        difficulty: input.difficulty.unwrap_or(5),
        status: input.status.unwrap_or_else(|| "PLANNED".to_string()),
        sud_before: input.sud_before,
        sud_after: input.sud_after,
        notes: input.notes.unwrap_or_default(),
    };
    let mut store = state.store.write().await;
    store.sessions.push(record.clone());
    let _ = save_store(&state.data_path, &store);
    Ok((StatusCode::CREATED, Json(record)))
}

async fn update_session(
    headers: HeaderMap,
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(input): Json<SessionInput>,
) -> Result<Json<SessionRecord>, StatusCode> {
    require_token(&headers, &state).await?;
    let mut store = state.store.write().await;
    let record = store
        .sessions
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    record.patient_id = input.patient_id;
    record.scene = input.scene;
    if let Some(d) = input.difficulty {
        record.difficulty = d;
    }
    if let Some(st) = input.status {
        record.status = st;
    }
    if input.sud_before.is_some() {
        record.sud_before = input.sud_before;
    }
    if input.sud_after.is_some() {
        record.sud_after = input.sud_after;
    }
    if let Some(notes) = input.notes {
        record.notes = notes;
    }
    let updated = record.clone();
    let _ = save_store(&state.data_path, &store);
    Ok(Json(updated))
}

async fn delete_session(
    headers: HeaderMap,
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<StatusCode, StatusCode> {
    require_token(&headers, &state).await?;
    let mut store = state.store.write().await;
    let before = store.sessions.len();
    store.sessions.retain(|s| s.id != id);
    if store.sessions.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    let _ = save_store(&state.data_path, &store);
    Ok(StatusCode::NO_CONTENT)
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<WsParams>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let role = params.role.unwrap_or_else(|| "client".to_string());
    let session_id = params.session_id.unwrap_or_else(|| "default".to_string());
    ws.on_upgrade(move |socket| handle_socket(socket, state, role, session_id))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>, role: String, session_id: String) {
    info!(role = %role, session_id = %session_id, "WebSocket connected");
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    let tx = state.tx.clone();
    let role_clone = role.clone();
    let session_clone = session_id.clone();
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            info!(role = %role_clone, session_id = %session_clone, msg = %text, "Forwarding message");
            let _ = tx.send(text);
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    info!(role = %role, session_id = %session_id, "WebSocket disconnected");
}

#[tokio::main]
async fn main() {
    let data_path = PathBuf::from(
        std::env::var("VIVIO_DATA_PATH").unwrap_or_else(|_| DEFAULT_DATA_PATH.to_string()),
    );
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("serve");

    match command {
        "seed" => match seed_fixtures(&data_path) {
            Ok(data) => {
                println!(
                    "Фикстуры успешно загружены в {}: пациентов={}, сессий={}",
                    data_path.display(),
                    data.patients.len(),
                    data.sessions.len()
                );
            }
            Err(e) => {
                eprintln!("Ошибка загрузки фикстур: {}", e);
                std::process::exit(1);
            }
        },
        "status" => {
            let data = load_store(&data_path);
            println!("Файл хранилища: {}", data_path.display());
            println!("Пациентов: {}", data.patients.len());
            println!("Сессий: {}", data.sessions.len());
            println!("Активных токенов: {}", data.tokens.len());
        }
        "help" | "--help" | "-h" => {
            println!("VIVIO Bridge CLI");
            println!("  serve   Запустить HTTP API и WebSocket-сервер (по умолчанию)");
            println!("  seed    Загрузить демо-фикстуры пациентов и сессий");
            println!("  status  Показать статистику локального хранилища");
        }
        _ => {
            tracing_subscriber::fmt::init();
            let store = Arc::new(RwLock::new(load_store(&data_path)));
            let (tx, _rx) = broadcast::channel::<String>(256);
            let state = Arc::new(AppState {
                data_path,
                store,
                tx,
            });

            let app = Router::new()
                .route("/health", get(health))
                .route("/ws", get(ws_handler))
                .route("/api/auth/login", post(login))
                .route("/api/auth/me", get(me))
                .route("/api/auth/logout", post(logout))
                .route("/api/patients", get(list_patients).post(create_patient))
                .route(
                    "/api/patients/:id",
                    put(update_patient).delete(delete_patient),
                )
                .route("/api/sessions", get(list_sessions).post(create_session))
                .route(
                    "/api/sessions/:id",
                    put(update_session).delete(delete_session),
                )
                .layer(CorsLayer::permissive())
                .with_state(state);

            let port: u16 = std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8765);
            let addr = SocketAddr::from(([0, 0, 0, 0], port));
            info!("VIVIO Bridge listening on http://{}", addr);

            let listener = tokio::net::TcpListener::bind(addr)
                .await
                .expect("bind bridge port");
            axum::serve(listener, app).await.expect("serve bridge");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_fixtures_creates_demo_data() {
        let mut temp_path = std::env::temp_dir();
        temp_path.push(format!("vivio_test_{}.json", Uuid::new_v4()));

        let data = seed_fixtures(&temp_path).expect("seed should succeed");
        assert_eq!(data.patients.len(), 3);
        assert_eq!(data.sessions.len(), 3);
        assert!(temp_path.exists());

        let loaded = load_store(&temp_path);
        assert_eq!(loaded.patients[0].id, "pat-1");

        let _ = fs::remove_file(&temp_path);
    }

    #[test]
    fn extract_bearer_parses_valid_and_invalid_headers() {
        let mut headers = HeaderMap::new();
        assert_eq!(extract_bearer(&headers), None);

        headers.insert("authorization", "Basic abc123".parse().unwrap());
        assert_eq!(extract_bearer(&headers), None);

        headers.insert("authorization", "Bearer secret-token".parse().unwrap());
        assert_eq!(extract_bearer(&headers), Some("secret-token".to_string()));
    }
}
