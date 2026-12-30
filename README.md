# VIVIO Core

Рабочее место психотерапевта для управления VR-сеансами **VIVIO** (`VRTherapy`, Unreal Engine 5.8).

## Архитектура

Гибридная схема **offline-first**:
- **Локально на ПК терапевта:** активная сессия работает без интернета через лёгкий WebSocket-мост на **Rust (`axum` + `tokio`)**, готовый к упаковке в **Tauri**.
- **Облако / сервер:** централизованная база пациентов и протоколов сессий (из основного бэкенда `Kkiritto/Vivio`).
- **VR-клиент:** [`MrSashaassasin/VRTherapy`](https://github.com/MrSashaassasin/VRTherapy) (Unreal Engine 5.8).

```text
React PWA / Tauri UI ──WebSocket──► VIVIO Bridge (Rust, :8765) ──WebSocket──► UE 5.8 (VRTherapy)
                                                                            └─ или ue5-emulator.html
```

## Структура репозитория

```text
Vivio-Core/
├── frontend/                  # React 19 + Vite + SCSS + PWA (manifest.webmanifest, sw.js)
│   └── public/
│       └── ue5-emulator.html  # Браузерный эмулятор UE 5.8 для тестов без шлема
├── bridge/                    # Локальный WebSocket-мост на Rust (axum + tokio)
├── src-tauri/                 # Конфигурация десктоп-приложения Tauri v2
├── docs/
│   └── UE5_PROTOCOL.md        # Спецификация JSON-команд (load_scene, pause, emergency_pause, SUD)
└── .github/workflows/ci.yml   # CI: сборка и линтинг frontend + cargo check bridge
```

## Быстрый старт

### 1. Frontend (PWA + эмулятор UE 5.8)
```bash
cd frontend
npm install
npm run dev
```
Эмулятор UE 5.8 будет доступен по адресу: `http://localhost:5173/ue5-emulator.html`.

### 2. Локальный WebSocket-мост (Rust)
```bash
cd bridge
cargo run
```
Проверка состояния: `http://127.0.0.1:8765/health`.

## Связанные репозитории

- [`MrSashaassasin/VRTherapy`](https://github.com/MrSashaassasin/VRTherapy) — VR-приложение на Unreal Engine 5.8.
- [`Kkiritto/Vivio`](https://github.com/Kkiritto/Vivio) — исходная веб-панель и серверная часть (React + Spring Boot).
- [`susanochko/Vivio`](https://github.com/susanochko/Vivio) — промо-лендинг проекта.
