# Техническое задание: FortniteRegionLock (MVP)

## 1. Назначение проекта

Десктоп-приложение с GUI для Windows, позволяющее контролировать, к каким игровым серверам (по IP-диапазонам облачных провайдеров AWS и Google) подключается Fortnite, с целью приоритизации подключения к серверам региона Stockholm (AWS `eu-north-1` и близкие регионы Google).

## 2. Общие технические требования

| Параметр | Значение |
|---|---|
| Платформа | Windows 10/11 (только Windows) |
| Фреймворк | **Tauri** (Rust-бэкенд + веб-фронтенд) |
| Язык бэкенда | Rust |
| Фронтенд | React + Vite + TypeScript |
| Архитектура бэкенда | DDD (Domain-Driven Design), Cargo workspace |
| Интерфейс | Полноценный GUI: таблицы, кнопки, live-статус |
| Права запуска | Требуются права администратора (для firewall-правил) |
| Зависимости | Без ограничений — приоритет удобству разработки |

## 3. Стек зависимостей

### 3.1. Принцип разделения

**Логика работы с игровым UDP-трафиком (блокировка/allow и мониторинг активных подключений) реализуется только через нативный Windows API** (крейт `windows` — официальные биндинги Microsoft, аналог `<windows.h>`), без `netsh`, `pcap`/Npcap или иных сторонних сетевых абстракций. Это даёт честный низкоуровневый контроль: per-process фильтрация, точный remote IP для UDP-потоков, без зависимости от стороннего драйвера (Npcap) в системе пользователя.

**Всё остальное** (HTTP, JSON, ICMP-пинг серверов, логирование) — свободный выбор удобных крейтов.

### 3.2. Rust (бэкенд)

| Задача | Реализация |
|---|---|
| **Блокировка/allow UDP-трафика Fortnite** | **WFP (Windows Filtering Platform)** через крейт `windows` — свой provider/sublayer, filter per-process (`FWPM_CONDITION_ALE_APP_ID`), permit/block по CIDR на слое `FWPM_LAYER_ALE_AUTH_CONNECT_V4`/`RESOURCE_ASSIGNMENT_V4` |
| **Мониторинг текущих UDP-подключений (live-статус)** | **WFP callout** на слое `FWPM_LAYER_ALE_FLOW_ESTABLISHED_V4` через крейт `windows` — точный remote IP UDP-потоков в реальном времени |
| HTTP-запросы (скачивание JSON AWS/Google) | `reqwest` (+ `tokio`) |
| Async runtime | `tokio` |
| Пинг серверов (ICMP, не игровой трафик) | `surge-ping` |
| JSON-сериализация | `serde`, `serde_json` |
| Логирование | `tracing`, `tracing-subscriber` |
| Локальный кэш/конфиг | `serde_json` + файловая система (`std::fs`) |
| Тесты | встроенный `#[test]`, `mockall` для мока трейтов-репозиториев |

### 3.2. Frontend

| Задача | Библиотека |
|---|---|
| Фреймворк | React + TypeScript |
| Сборка | Vite |
| UI-компоненты | Ant Design / Mantine (на выбор при реализации) |
| Графики (опционально, RTT-визуализация) | `recharts` |
| Состояние | React Context / Zustand |

**Примечание по Npcap:** для работы `pcap`-крейта на целевой машине должен быть установлен Npcap (либо приложение должно проверять его наличие при старте и подсказывать пользователю установить, если отсутствует).

## 4. Функциональные требования

### 4.1. Автоподгрузка IP-диапазонов

- Источники:
  - **AWS**: `https://ip-ranges.amazonaws.com/ip-ranges.json` — фильтр по `region` (в первую очередь `eu-north-1`)
  - **Google**: `https://www.gstatic.com/ipranges/cloud.json` и `https://www.gstatic.com/ipranges/goog.json`
- Скачивание — `reqwest`, парсинг — `serde_json`, реализация в `infrastructure/serialization`.
- Локальный кэш скачанных списков (`%APPDATA%\FortniteRegionLock\cache\`), с TTL и ручным обновлением по кнопке "Обновить" в GUI.
- Список UDP-портов Fortnite вынесен в отдельный конфиг-файл (JSON), редактируется без пересборки приложения.

### 4.2. Контроль разрешённых/запрещённых серверов

- Реализация через **WFP (Windows Filtering Platform)**, крейт `windows`:
  - Создаётся собственный **provider** и **sublayer** (изолированный namespace правил приложения).
  - Фильтрация **per-process** — только трафик `FortniteClient-Win64-Shipping.exe`, через условие `FWPM_CONDITION_ALE_APP_ID`; остальной трафик системы не затрагивается.
  - Для каждого разрешённого CIDR — filter с action `PERMIT` на слое `FWPM_LAYER_ALE_AUTH_CONNECT_V4`/`RESOURCE_ASSIGNMENT_V4` (UDP).
  - Базовый filter с action `BLOCK` на весь остальной UDP-трафик процесса (более низкий weight/приоритет, чем permit-правила).
  - Динамическое добавление/удаление отдельных CIDR — без необходимости пересоздавать весь набор правил.
- Полный откат — удаление всего provider одним вызовом (`FwpmProviderDeleteByKey0`), гарантированно снимает все правила приложения без остатков.

### 4.3. Отображение текущего подключения (live-статус)

- Реализация через **WFP callout** на слое `FWPM_LAYER_ALE_FLOW_ESTABLISHED_V4` (крейт `windows`) — даёт точный remote IP установленных UDP-потоков конкретного процесса, без стороннего Npcap-драйвера.
- Callout регистрируется в рамках того же WFP-provider, что и правила фильтрации (п. 4.2); при появлении нового потока — событие обрабатывается в фоновом `tokio`-таске Rust-стороны, remote IP матчится с загруженными диапазонами (провайдер/регион).
- Обновления пушатся во фронтенд через Tauri-события (`emit`/`listen`), без поллинга с фронта.
- В GUI — всегда видимый виджет: текущий remote IP, провайдер, регион, RTT.

### 4.4. Тест подключения без Fortnite

- Проверка доступности серверов из allow-листа без запуска игры:
  - ICMP-пинг через `surge-ping` (доступность + RTT одновременно).
  - Опционально TCP-connect тест на известных открытых портах для проверки "жив ли хост".
- Результат — таблица в GUI: reachable/unreachable, RTT, статус-иконка.

### 4.5. Сортировка серверов по пингу

- Для каждого CIDR определяются репрезентативные IP (первый/последний адрес подсети либо семплирование при широких диапазонах).
- Массовый пинг через `surge-ping`, распараллеленный через `tokio::spawn` для всех адресов одновременно.
- Результаты сортируются по среднему RTT и отображаются в таблице GUI с возможностью сортировки по столбцам.

## 5. Архитектура (DDD, Cargo workspace + Tauri + Frontend)

```
fortnite-region-lock/
├── Cargo.toml                     # workspace root
├── crates/
│   ├── domain/                    # чистый Rust, 0 внешних зависимостей
│   │   └── src/
│   │       ├── value_objects/
│   │       │   ├── ip_cidr.rs
│   │       │   ├── cloud_provider.rs
│   │       │   ├── region_code.rs
│   │       │   └── ping_result.rs
│   │       ├── entities/
│   │       │   ├── server_endpoint.rs
│   │       │   └── active_connection.rs
│   │       ├── repositories/      # traits (интерфейсы)
│   │       │   ├── ip_range_repository.rs
│   │       │   ├── firewall_repository.rs
│   │       │   ├── connection_monitor.rs
│   │       │   └── ping_service.rs
│   │       └── services/
│   │           ├── region_filter_policy.rs
│   │           └── ping_ranking_service.rs
│   │
│   ├── application/               # зависит только от domain
│   │   └── src/
│   │       ├── use_cases/
│   │       │   ├── fetch_ip_ranges.rs
│   │       │   ├── apply_firewall_rules.rs
│   │       │   ├── clear_firewall_rules.rs
│   │       │   ├── watch_active_connections.rs
│   │       │   ├── ping_all_servers.rs
│   │       │   └── test_connectivity.rs
│   │       └── dto/
│   │
│   └── infrastructure/            # реализации: windows (WFP) для UDP-логики, reqwest/surge-ping для остального
│       └── src/
│           ├── network/
│           │   ├── reqwest_ip_range_fetcher.rs
│           │   ├── wfp_firewall_repository.rs     # WinAPI (windows crate)
│           │   ├── wfp_connection_monitor.rs       # WinAPI (windows crate)
│           │   └── surge_ping_service.rs
│           ├── serialization/
│           │   ├── aws_ip_range_parser.rs
│           │   └── google_ip_range_parser.rs
│           ├── logging/
│           │   └── tracing_adapter.rs
│           └── cache/
│               └── file_cache.rs
│
├── src-tauri/                     # Composition Root
│   ├── src/
│   │   ├── main.rs                # сборка зависимостей, регистрация команд
│   │   └── commands/
│   │       ├── fetch_commands.rs
│   │       ├── firewall_commands.rs
│   │       ├── ping_commands.rs
│   │       ├── watch_commands.rs   # emit событий во фронт
│   │       └── test_commands.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
│
└── src-frontend/
    ├── src/
    │   ├── components/
    │   │   ├── ServerTable.tsx
    │   │   ├── RegionSelector.tsx
    │   │   ├── LiveConnectionStatus.tsx
    │   │   ├── RulesControlPanel.tsx
    │   │   └── PingRankingChart.tsx
    │   ├── hooks/
    │   │   └── useTauriEvents.ts
    │   └── App.tsx
    ├── package.json
    └── vite.config.ts
```

**Принцип зависимостей между слоями:**
`domain` → не зависит ни от чего (ни от Rust-крейтов вроде reqwest/pcap, ни от Tauri).
`application` → зависит только от `domain` (через traits-репозитории).
`infrastructure` → реализует traits из `domain`, содержит все внешние крейты.
`src-tauri` → Composition Root: собирает конкретные реализации, регистрирует `#[tauri::command]`.
`src-frontend` → обычный React-проект, общается с бэкендом только через `invoke`/`listen`.

## 6. GUI — экраны и элементы управления

| Экран/компонент | Функция |
|---|---|
| **RegionSelector** | Выбор провайдера (AWS/Google) и региона (по умолчанию `eu-north-1`) |
| **ServerTable** | Таблица всех загруженных серверов: IP/CIDR, провайдер, регион, RTT, статус (reachable/unreachable), сортировка по столбцам |
| **RulesControlPanel** | Кнопки "Включить фильтр" / "Обновить правила" / "Сбросить все правила" (с подтверждением на сброс), индикатор текущего состояния (Активно/Выключено) |
| **LiveConnectionStatus** | Постоянно видимый виджет: текущий IP подключения Fortnite, провайдер, регион, RTT — обновляется в реальном времени через Tauri-события |
| **Кнопка "Обновить списки"** | Триггерит `fetch_ip_ranges` для AWS и Google, индикатор загрузки |
| **Кнопка "Пропинговать все"** | Массовый пинг всех загруженных серверов, обновление таблицы |
| **Кнопка "Тест доступности"** | Прогон reachability-теста по allow-листу без запуска игры |

## 7. Нефункциональные требования и ограничения

1. **Обязательный запуск от администратора** — проверка прав при старте (elevation через манифест приложения), т.к. работа с WFP (BFE — Base Filtering Engine) требует повышенных прав.
2. **Изоляция правил по процессу** — все WFP-правила должны фильтровать трафик только конкретного `.exe` Fortnite, не затрагивая остальную систему.
3. **Безопасный и полный откат** — кнопка "Сбросить все правила" обязана гарантированно удалять весь WFP-provider приложения (правила + callout), без остатков в системе.
4. **Отсутствие зависимости от сторонних драйверов** — благодаря использованию WFP вместо `pcap`/Npcap, приложению не требуется установка дополнительного ПО для захвата пакетов.
5. **Логирование** — все действия (применение/снятие правил, ошибки сети, результаты пинга) логируются через `tracing` в файл (для последующей диагностики) и частично отображаются в GUI (лог-панель или тосты).
6. **Live-обновления без поллинга фронта** — весь push статуса подключения реализован через Tauri events, а не через периодический `invoke` с фронтенда.
7. **Персистентность правил** — по умолчанию WFP-правила не должны переживать перезагрузку системы без явного запроса пользователя (опция "сохранять правила при перезапуске" — на усмотрение реализации).

## 8. Явно вне рамок MVP

- Поддержка macOS/Linux.
- Полноценная поддержка IPv6 (фокус MVP — IPv4).
- Поддержка облачных провайдеров, кроме AWS и Google.
- Автозапуск приложения вместе с Fortnite / трей-режим с автоопределением запуска игры.
- Уведомления/алерты (push, email и т.п.) — только внутриприложенческий GUI-статус.

## 9. Порядок реализации (предлагаемый)

1. **Domain-слой** (`ip_cidr`, `region_filter_policy`, `ping_ranking_service`) — покрыть unit-тестами, без внешних зависимостей.
2. **Infrastructure: загрузка и парсинг** (`reqwest_ip_range_fetcher` + `aws/google_ip_range_parser`) — использовать в связке с кнопкой "Обновить списки" в GUI.
3. **Infrastructure: пинг** (`surge_ping_service`) — использовать в связке с "Пропинговать все" и таблицей сортировки.
4. **Infrastructure: firewall** (`wfp_firewall_repository`, крейт `windows`) — реализация apply/clear правил через WFP, кнопки "Включить фильтр"/"Сбросить" (наиболее рискованная и сложная часть — начинать с неё пораньше).
5. **Infrastructure: мониторинг** (`wfp_connection_monitor`, крейт `windows`) — реализация live-статуса подключения через WFP callout.
6. **Tauri Composition Root** — регистрация всех команд, связка с use case'ами.
7. **Frontend** — компоненты таблицы, селектора региона, панели управления правилами, live-виджета; подписка на Tauri-события.
8. **Сквозное тестирование** — ручная проверка на реальном Fortnite: применение правил → запуск матчмейкинга → проверка live-статуса → сброс правил.