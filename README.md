# VIVIO Core

Рабочее место психотерапевта для управления VR-сеансами **VIVIO** (`VRTherapy`, Unreal Engine 5.8).

## Архитектура

Гибридная схема **offline-first**:
- **Локально на ПК терапевта:** активная сессия работает без интернета через лёгкий сервер на **Rust (`axum` + `tokio`)** (JSON CRUD API + Bearer Token + WebSocket-мост + CLI-фикстуры), готовый к упаковке в **Tauri**.
- **Облако / сервер:** централизованная база пациентов и протоколов сессий (из основного бэкенда `Kkiritto/Vivio`).
- **VR-клиент:** [`MrSashaassasin/VRTherapy`](https://github.com/MrSashaassasin/VRTherapy) (Unreal Engine 5.8).

```text
React PWA / Tauri UI ──HTTP/REST (Token) + WebSocket──► VIVIO Bridge (Rust, :8765) ──WebSocket──► UE 5.8 (VRTherapy)
                                                                                                └─ или ue5-emulator.html
```

## Возможности (по чеклисту)

1. **Back API (JSON CRUD, Rust `axum`):**
   - `GET/POST /api/patients`, `PUT/DELETE /api/patients/:id`
   - `GET/POST /api/sessions`, `PUT/DELETE /api/sessions/:id`
   - `GET /health`
2. **SPA (React 19 + Vite + SCSS + PWA):** `frontend/` (`manifest.webmanifest`, `sw.js`).
3. **Интеграция Front + Back:** клиент [`frontend/src/api/bridgeApi.js`](frontend/src/api/bridgeApi.js).
4. **Консольные команды (CLI) с фикстурами:**
   - `cargo run -- seed` — загрузить демо-фикстуры пациентов и сессий в `data/vivio_store.json`
   - `cargo run -- status` — показать количество пациентов, сессий и активных токенов
   - `cargo run -- serve` — запустить HTTP/WebSocket-сервер
5. **Socket Back:** WebSocket-сервер `/ws?role=<client|ue5>&sessionId=<id>` в `bridge/src/main.rs`.
6. **Socket Front:** WebSocket-клиент [`frontend/src/api/ueSocket.js`](frontend/src/api/ueSocket.js).
7. **Авторизация (Bearer Token):** `POST /api/auth/login`, `GET /api/auth/me`, `POST /api/auth/logout`.
8. **Docker:** `bridge/Dockerfile`, `frontend/Dockerfile` и `docker-compose.yml`.

## Быстрый старт

### Через Docker Compose
```bash
docker compose up --build
```
- Frontend (PWA): `http://localhost:5173`
- Эмулятор UE 5.8: `http://localhost:5173/ue5-emulator.html`
- API + WebSocket: `http://127.0.0.1:8765`

### Локально
```bash
# 1. Загрузить демо-фикстуры и запустить Rust-бэкенд
cd bridge
cargo run -- seed
cargo run -- serve

# 2. Запустить React PWA
cd ../frontend
npm install
npm run dev
```

## Связанные репозитории

- [`MrSashaassasin/VRTherapy`](https://github.com/MrSashaassasin/VRTherapy) — VR-приложение на Unreal Engine 5.8.
- [`Kkiritto/Vivio`](https://github.com/Kkiritto/Vivio) — исходная веб-панель и серверная часть (React + Spring Boot).
- [`susanochko/Vivio`](https://github.com/susanochko/Vivio) — промо-лендинг проекта.
