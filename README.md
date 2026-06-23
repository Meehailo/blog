# Blog на Rust

блог-система в одном Cargo workspace.

Проект содержит 4 крейта:

| Крейт | Назначение |
| --- | --- |
| `blog-server` | HTTP API на `actix-web`, gRPC API на `tonic`, PostgreSQL через `sqlx`, JWT, Argon2, tracing |
| `blog-client` | Клиентская библиотека с единым интерфейсом для HTTP и gRPC |
| `blog-cli` | CLI-клиент поверх `blog-client` |
| `blog-wasm` | WASM-модуль для браузера, работает напрямую с HTTP API |

## Архитектура

`blog-server` разделён на слои:

```text
src/
├── domain/          # доменные модели и ошибки
├── application/     # бизнес-логика авторизации и постов
├── data/            # PostgreSQL-репозитории
├── infrastructure/  # БД, JWT, logging
└── presentation/    # HTTP handlers, JWT middleware, gRPC service
```

HTTP и gRPC используют одни и те же application-сервисы, чтобы не дублировать бизнес-логику.

## Требования

Нужно установить:

- Rust stable;
- Docker / Docker Compose;
- `wasm-pack` для сборки WASM:

```bash
cargo install wasm-pack
```

## Быстрый запуск

### 1. Поднять PostgreSQL

```bash
docker compose up -d postgres
```

### 2. Создать `.env`

```bash
cp .env.example .env
cp .env.example blog-server/.env
```

Проверьте значение `JWT_SECRET`: оно должно быть длиннее 32 символов.

### 3. Собрать workspace

```bash
cargo build --workspace
```

### 4. Запустить сервер

```bash
cargo run -p blog-server
```

Сервер поднимет:

- HTTP API: `http://localhost:8080`
- gRPC API: `http://localhost:50051`

Миграции применяются автоматически при старте сервера.

## HTTP API через curl

### Регистрация

```bash
curl -s -X POST http://localhost:8080/api/auth/register \
  -H 'Content-Type: application/json' \
  -d '{"username":"ivan","email":"ivan@example.com","password":"secret123"}'
```

Ответ содержит `token`. Его можно сохранить в переменную:

```bash
TOKEN="сюда_вставить_token"
```

### Логин

```bash
curl -s -X POST http://localhost:8080/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"ivan","password":"secret123"}'
```

### Создать пост

```bash
curl -s -X POST http://localhost:8080/api/posts \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Мой первый пост","content":"Содержание поста"}'
```

### Список постов

```bash
curl -s 'http://localhost:8080/api/posts?limit=20&offset=0'
```

### Получить пост

```bash
curl -s http://localhost:8080/api/posts/1
```

### Обновить пост

```bash
curl -s -X PUT http://localhost:8080/api/posts/1 \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Обновлённый заголовок","content":"Обновлённый текст"}'
```

### Удалить пост

```bash
curl -i -X DELETE http://localhost:8080/api/posts/1 \
  -H "Authorization: Bearer $TOKEN"
```

## CLI

CLI по умолчанию работает через HTTP.

### Регистрация

```bash
cargo run -p blog-cli -- register \
  --username ivan \
  --email ivan@example.com \
  --password secret123
```

После регистрации токен сохраняется в файл `.blog_token`.

### Логин

```bash
cargo run -p blog-cli -- login \
  --username ivan \
  --password secret123
```

### Создать пост через HTTP

Перед `create`, `update` и `delete` нужно выполнить `register` или `login` из корня проекта. CLI сохраняет JWT в файл `.blog_token` в текущей директории.

```bash
cargo run -p blog-cli -- create \
  --title "Мой первый пост" \
  --content "Содержание"
```

### Создать пост через gRPC

```bash
cargo run -p blog-cli -- --grpc create \
  --title "Мой первый пост через gRPC" \
  --content "Содержание"
```

### Получить пост

```bash
cargo run -p blog-cli -- get --id 1
```

### Обновить пост

```bash
cargo run -p blog-cli -- update \
  --id 1 \
  --title "Новый заголовок" \
  --content "Новый текст"
```

### Удалить пост

```bash
cargo run -p blog-cli -- delete --id 1
```

### Список постов

```bash
cargo run -p blog-cli -- list --limit 20 --offset 0
```

## gRPC через CLI

У всех команд можно добавить глобальный флаг `--grpc`:

```bash
cargo run -p blog-cli -- --grpc list --limit 10 --offset 0
```

Адрес сервера можно изменить через `--server`:

```bash
cargo run -p blog-cli -- --grpc --server http://localhost:50051 list
cargo run -p blog-cli -- --server http://localhost:8080 list
```

## WASM-фронтенд

### 1. Собрать WASM

Команду нужно выполнить из корня проекта. Она создаст файл `blog-wasm/pkg/blog_wasm.js`, который подключает корневой `index.html`.

```bash
wasm-pack build blog-wasm --target web --out-dir pkg
```

### 2. Запустить статический сервер из корня проекта

```bash
python3 -m http.server 8000
```

Откройте в браузере:

```text
http://localhost:8000
```

WASM-фронтенд обращается к HTTP API сервера на `http://localhost:8080`.

## Полезные команды

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

## Диагностика запуска

Проверить, что запущен именно Rust-сервер на `8080`, а не другой процесс:

```bash
curl -i http://localhost:8080/health
```

Ожидаемый ответ:

```json
{"status":"ok"}
```

Проверить публичный список постов:

```bash
curl -i 'http://localhost:8080/api/posts?limit=10&offset=0'
```

Если CLI на `create` возвращает `resource not found`, сначала проверьте:

```bash
curl -i http://localhost:8080/health
cargo run -p blog-cli -- login --username ivan --password secret123
cargo run -p blog-cli -- create --title "Пост" --content "Текст"
```

Если в браузере видно запросы вида `GET /?username=...`, значит WASM-модуль не загрузился. Выполните:

```bash
wasm-pack build blog-wasm --target web --out-dir pkg
python3 -m http.server 8000
```
