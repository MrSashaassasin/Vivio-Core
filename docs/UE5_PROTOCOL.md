# Протокол взаимодействия VIVIO ↔ Unreal Engine 5.8 (WebSocket JSON)

Канал связи: `ws://127.0.0.1:8765/ws?role=<client|ue5>&sessionId=<id>`

- `role=client` — панель управления терапевта (React PWA / Tauri).
- `role=ue5` — VR-приложение `VRTherapy` на Unreal Engine 5.8 (или эмулятор `ue5-emulator.html`).

## Общий формат сообщения

```json
{
  "type": "load_scene",
  "sessionId": "session-1",
  "timestamp": "2026-12-30T15:50:00Z",
  "payload": {}
}
```

## Команды: Терапевт (`client`) → VR (`ue5`)

| `type` | `payload` | Описание |
|---|---|---|
| `load_scene` | `{ "scene": "Beach_scene" }` | Загрузка уровня UE 5.8 (`Beach_scene`, `Waterfall_scene`, `MeadowMain`, `MeadowRain`, `BridgeHeight`, `city`, `ClosingRoom`) |
| `set_difficulty` | `{ "level": 5 }` | Интенсивность экспозиции (1–10) |
| `pause` | `{ "reason": "discussion" }` | Обычная пауза (замирание картинки для беседы) |
| `emergency_pause` | `{ "targetScene": "Beach_scene" }` | Экстренная пауза (мгновенный перенос в безопасную сцену) |
| `resume` | `{}` | Возобновление сеанса |
| `sud_update` | `{ "score": 4, "stage": "DURING" }` | Фиксация уровня тревоги SUD (0–10) |
| `end_session` | `{}` | Завершение сессии и возврат в `L_XRTemplate` |

## События: VR (`ue5`) → Терапевт (`client`)

| `type` | `payload` | Описание |
|---|---|---|
| `heartbeat` | `{ "fps": 90, "scene": "Beach_scene", "state": "RUNNING" }` | Телеметрия шлема (раз в 1–2 с) |
| `scene_loaded` | `{ "scene": "Beach_scene" }` | Подтверждение загрузки уровня |
| `state_changed` | `{ "state": "PAUSED" }` | Изменение состояния (`IDLE`, `RUNNING`, `PAUSED`, `EMERGENCY`) |
| `error` | `{ "message": "..." }` | Сообщение об ошибке на стороне UE 5.8 |
