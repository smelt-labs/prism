<div align="center" width="100%">
    <img src="./apps/web/public/icon.svg" width="128" alt="Prism Logo" />
</div>

# Prism

Prism is a privacy-focused, cookie-free, high-performance self-hosted web analytics platform inspired by [Umami](https://github.com/umami-software/umami), rewritten from scratch in **Rust (Axum)**, **PostgreSQL**, and **React**.

<a target="_blank" href="https://github.com/smelt-labs/prism"><img src="https://img.shields.io/github/stars/smelt-labs/prism?style=flat" alt="GitHub Stars" /></a> <a target="_blank" href="https://github.com/smelt-labs/prism"><img src="https://img.shields.io/badge/rust-axum-orange?logo=rust" alt="Rust + Axum" /></a> <a target="_blank" href="https://github.com/smelt-labs/prism"><img src="https://img.shields.io/badge/database-PostgreSQL-336791?logo=postgresql" alt="PostgreSQL" /></a> <a target="_blank" href="https://github.com/smelt-labs/prism"><img src="https://img.shields.io/badge/frontend-react%2019-61dafb?logo=react" alt="React 19" /></a> <a target="_blank" href="https://github.com/smelt-labs/prism"><img src="https://img.shields.io/badge/license-MIT-green" alt="License MIT" /></a>

## ⭐ Features

- **Cookie-Free & Privacy-First**: Deterministic UUIDv5 session/visit hashing with monthly rotating salt (GDPR/CCPA friendly)
- **Lightweight Tracker (`/script.js`)**: Auto-tracks pageviews, SPA navigation (`pushState` / `popstate`), custom events (`data-prism-event` / `data-umami-event`), `window.prism.track()`, and `identify()`
- **Rich Analytics**: Views, Visitors, Visits, Bounce Rate, Visit Duration, Hourly/Daily Timeseries, Pages, Referrers, Browsers, OS, Devices, Countries, UTM Campaigns, and Custom Events
- **Real-Time Dashboard**: Active visitors (5-min window), 30-min Realtime Feed, and live **WebSocket** (`/ws`) updates
- **Public Share Links**: Read-only `/share/:slug` analytics dashboards
- **Bot Filtering & Geo Headers**: Automatic bot detection and CDN geo header extraction (`cf-ipcountry`, `x-vercel-ip-country`, `cloudfront-viewer-country`)
- **Single-Binary Deployment**: Embedded React UI via `rust-embed` + `docker/docker-compose.yml` with PostgreSQL 16

## 🏗️ Monorepo Structure

```text
prism/
├── apps/
│   └── web/               # React 19 + Vite + Tailwind v4 frontend
├── crates/
│   ├── prism-core/        # Config, errors, PostgreSQL models, UA/bot detection, privacy hashing
│   └── prism-server/      # Axum ingestion (/api/send, /script.js), analytics API, WS, embedded UI
├── docker/                # Multi-stage Dockerfile & docker-compose.yml (with PostgreSQL 16)
├── Cargo.toml             # Cargo workspace root
└── package.json           # npm workspace root
```

## 🔧 How to Install

### 🐳 Docker Compose (Recommended)

```bash
git clone https://github.com/smelt-labs/prism.git
cd prism
docker compose -f docker/docker-compose.yml up -d --build
```

Prism will be available at `http://localhost:3003`.

### 💪🏻 Non-Docker (From Source)

Requirements: **Rust** (stable), **Node.js** >= 22, **PostgreSQL** 15+

```bash
git clone https://github.com/smelt-labs/prism.git
cd prism

# 1. Build the embedded React frontend
npm install
npm run build:web

# 2. Configure PostgreSQL & run the Rust server
export DATABASE_URL="postgres://prism:prism@localhost:5432/prism"
cargo run --release -p prism-server
```

## ⚙️ Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `PRISM_HOST` | `0.0.0.0` | Bind address |
| `PRISM_PORT` | `3003` | HTTP & WebSocket port |
| `DATABASE_URL` | `postgres://prism:prism@localhost:5432/prism` | PostgreSQL connection string |
| `PRISM_APP_SECRET` | Random on startup | Salt/JWT signing secret |
| `RUST_LOG` | `prism=info,tower_http=info` | Tracing log filter |

## 🌿 Branching Workflow

- `development` — Active development & integration
- `staging` — Pre-release testing & QA
- `production` — Stable production releases
