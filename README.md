# Dwubój Olimpijski — Platforma Trenerska

Monorepo: Rust backend + Next.js 16 web (trener) + Kotlin Compose Android (zawodnik).

## Struktura
- `backend/` — Rust nightly, Axum, PostgreSQL, WebSocket
- `frontend-web/` — Next.js 16, tylko trener
- `android-app/` — Kotlin Compose, tylko zawodnik
- `infra/` — Docker Compose + Nginx na Oracle OCI (2 OCPU / 12 GB / 200 GB)
- `docs/ARCHITEKTURA.md` — pełny blueprint, model danych, zasada widoczności planu

## Zasada widoczności (najważniejsza)
Zawodnik widzi plan tylko na dziś + od 18:00 plan na jutro. Brak planu = "Brak zajęć".

## Start (dev)
```bash
# backend
cd backend && cargo +nightly run
# web
cd frontend-web && npm install && npm run dev
# android: otwórz android-app w Android Studio
# infra
cd infra && docker compose up -d
```

Szczegóły w `docs/ARCHITEKTURA.md`.
