## Oolimpica – Руководство по онбордингу разработчика (RU)

Добро пожаловать в проект Oolimpica.  
Этот документ – **практическое руководство для нового разработчика**:

- что это за система и какие у неё цели;
- как устроен репозиторий;
- как поднять окружение и запустить проект;
- как запускать тесты и вносить изменения безопасно.

За детальной архитектурой обращайтесь к `docs/ARCHITECTURE.md` и `docs/IMPLEMENTATION_PLAN.md`.

---

### 1. Кратко о продукте

Oolimpica – платформа для **любительских спортивных соревнований**:

- **Activity Designer** – конструктор форматов соревнований (визуальный редактор, мастер, DSL на Starlark).
- **Live Tracking** – онлайн‑трекер GPS c оффлайн‑поддержкой и серверным скорингом.
- **Социальный слой** – сообщества, группы (до 16 уровней), лента, форумы, сообщения.
- **Аналитика / скоринг** – сравнение результатов, лидеры, сравнение участков маршрута.

Бэкенд реализован как **Rust‑монолит** + Python‑сайдкары, поверх:

- PostgreSQL 16 + PostGIS + TimescaleDB;
- Redis, NATS, MinIO, Meilisearch;
- веб‑клиент – Nuxt 4 (Vue 3), мобильный – Flutter.

---

### 2. Структура репозитория

Из корня проекта:

```text
backend/        # Rust workspace: монолит, gateway, модули, общие библиотеки, миграции
services/       # Python-сервисы (аналитика, DSL, модерация и т.п.)
frontend/web/   # Nuxt 4 веб-приложение (Vue 3 + TS + Pinia + Vitest + Playwright)
mobile/flutter/ # Flutter-клиент (Android/iOS)
infra/          # Docker Compose и инфраструктура
docs/           # Архитектура, ADR, планы, диаграммы
proto/          # Protobuf/gRPC (на будущее)
tests/          # Кросс-сервисные тесты (E2E/нагрузка), если будут
Makefile        # Общие команды для разработки и CI
```

Rust‑workspace (`backend/Cargo.toml`):

- `monolith/` – основной HTTP‑API.
- `gateway/` – гейтвей (HTTP/gRPC/WebSocket).
- `modules/ool-*` – доменные модули (auth, activity, designer, maps, tracking, scoring, media, social и др.).
- `shared/ool-*` – общие типы и утилиты (domain, events, db, common).

---

### 3. Технологический стек

- **Backend**
  - Rust 1.84+, `axum`, `tower`, `sqlx`
  - PostgreSQL 16 + PostGIS + TimescaleDB
  - Redis, NATS, MinIO, Meilisearch
  - JWT, Argon2id, refresh‑сессии, TOTP (частично/планируется)

- **Сайдкары (Python)**
  - Python 3.12+, `uv`
  - FastAPI / Uvicorn по сервисам

- **Веб**
  - Nuxt 4 + Vue 3 + TypeScript
  - Pinia
  - Vitest + Vue Test Utils
  - Playwright (E2E‑smoke)

- **Мобильный**
  - Flutter 3.27.x, Dart 3.6.x
  - `flutter_map`, `geolocator`
  - Drift/SQLite для локального хранилища

---

### 4. Настройка окружения

#### 4.1. Необходимые инструменты

- Rust (через [`rustup`](https://rustup.rs/), компоненты `clippy`, `rustfmt`);
- Python 3.12+ и [`uv`](https://docs.astral.sh/uv/);
- Node.js 22+ c npm (в CI используется 22.22.x);
- Flutter SDK 3.27.x;
- Docker + Docker Compose.

#### 4.2. Клонирование и базовый bootstrap

```bash
git clone https://github.com/oolimpica/oolimpica.git
cd oolimpica

# 1) Поднять инфраструктуру (Postgres, Redis, NATS, Meilisearch, MinIO)
make infra-up

# 2) Установить зависимости Python-сервисов
make services-install

# 3) Применить миграции БД
make db-migrate
```

Теперь можно запускать основные компоненты:

```bash
# Rust-монолит (backend API)
make backend-run

# Python-сервисы (по мере надобности – в отдельной консоли)
make services-run

# Веб-фронтенд (Nuxt dev server)
make frontend-dev
```

Веб‑интерфейс будет доступен по адресу `http://127.0.0.1:3000`.

---

### 5. Тесты и проверки

Из корня репозитория:

```bash
make check      # Все статические проверки (Rust, Python, web, mobile)
make test       # Все тесты (Rust, Python, web unit, mobile)

make test-rust              # Только Rust-тесты
make test-python            # Только Python-тесты
make frontend-test-unit     # Unit+component тесты Nuxt (Vitest)
make frontend-test-e2e      # E2E smoke-тесты Playwright
make mobile-test            # Flutter-тесты
```

Рекомендуется:

- перед коммитом – минимум `make check`;
- перед крупным PR – `make test`.

CI прогоняет более строгий набор:

- Rust: `cargo fmt`, `cargo clippy`, `cargo test`;
- Python: `ruff`, `mypy`, `pytest`;
- Web: `npm run lint`, `npm run check`, `npm run test:e2e`, `npm run build`;
- Mobile: `flutter analyze`, `flutter test`.

---

### 6. Стиль кода и тестирования

- **Rust**
  - Используем типы из `backend/shared/ool-domain` и трейты репозиториев из `backend/shared/ool-db`.
  - Ошибки оформляем через `thiserror` + enum ошибок модуля; маппим на HTTP‑коды в маршрутах монолита.
  - Для SQL – `sqlx::query!` / `sqlx::query_as!` с compile‑time‑проверкой.
  - Именование тестов – как в `docs/IMPLEMENTATION_PLAN.md`:  
    `test_{действие}_when_{условие}_then_{ожидаемый_результат}`.

- **Python**
  - Зависимости через `uv` и `uv.lock`.
  - FastAPI‑приложения маленькие и чётко очерченные; общие типы/DTO переиспользуем.

- **Web**
  - Весь HTTP трафик идёт через `frontend/web/services/api/*` и фабрику `services/api/factory.ts`.
  - Cостояние – в Pinia‑сторах (`stores/*`).
  - Vitest – для unit/component, Playwright – для нескольких критичных пользовательских сценариев.

- **Mobile**
  - Состояние – через Riverpod.
  - Контракты с backend – синхронизируем по Rust DTO/роутам; избегаем «магических» полей.

---

### 7. С чего начать чтение кода

Рекомендуемые точки входа:

- **Домен и типы**
  - `backend/shared/ool-domain/src/*.rs` – доменные модели.
  - `backend/shared/ool-db/src/lib.rs` – трейты репозиториев.

- **HTTP‑интерфейс**
  - `backend/monolith/src/routes/*.rs` – эндпоинты по областям.
  - `backend/modules/*/src/service.rs` – бизнес‑логика модулей.

- **Фронтенд**
  - `frontend/web/app.vue`, `frontend/web/pages/*.vue` – верхнеуровневые страницы.
  - `frontend/web/stores/*.store.ts` – Pinia‑сторы.
  - `frontend/web/tests/*` – Vitest/Playwright‑тесты как «живые спецификации».

- **Мобильное приложение**
  - `mobile/flutter/lib/features/*` – по доменам (activities, tracking, maps, media, auth).

Для более широкого взгляда:

- `docs/ARCHITECTURE.md` – архитектура;
- `docs/IMPLEMENTATION_PLAN.md` – план разработки;
- `docs/AGENT_WORKPLAN.md` – план для агентов (но полезен и людям).

---

### 8. Работа с Git и CI

- Ветки:
  - фичи – от `develop` (или `main` по договорённости);
  - одна фича/багфикс – один PR.

- Перед пушем:
  - `make check`, а при необходимости `make test-*`;
  - если менялись Dart‑модели или аннотации Riverpod – прогнать `dart run build_runner build`;  
    CI проверяет, что сгенерированный код закоммичен.

- PR:
  - зелёный CI (все четыре джобы),
  - тесты на новую логику по мере возможности,
  - отсутствие новых warning‑ов Clippy/ruff/TS.

---

### 9. Куда смотреть, если что-то не заводится

- Инфраструктура:
  - `make infra-up` / `make infra-logs`,
  - порты Postgres/Redis/NATS/MinIO.
- Миграции:
  - `make db-migrate`,
  - логи `sqlx`.
- Сборка:
  - Rust: `cd backend && cargo check`,
  - Web: `cd frontend/web && npm run check`,
  - Mobile: `cd mobile/flutter && flutter analyze`.

Если обнаружите недостающий шаг или полезный трюк – дополняйте этот документ.

