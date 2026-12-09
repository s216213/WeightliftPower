# Platforma Trenerska — Dwubój Olimpijski

**Właściciel:** Jakub | **Data startu:** 2026-12-09
**Stack:** Rust (nightly, edition 2024/future) + Next.js 16+ + Kotlin Compose (Android native)
**Hosting:** Oracle Cloud OCI VM — 2 OCPU / 12 GB RAM / 200 GB disk, Docker Compose

## 1. Najważniejsza zasada
- **Zawodnik = tylko aplikacja Android.** Nie ma wersji web dla zawodnika.
- **Trener = tylko wersja webowa (Next.js).** Nie ma aplikacji trenera na Android.
- Backend jest jeden, wspólny. Rozróżnienie ról wymusza backend (RBAC), nie tylko UI.

## 2. Architektura
```
Android (Kotlin Compose) ──┐
                            ├─→ HTTPS / WSS → Rust API (Axum) → PostgreSQL 16
Web Trener (Next.js 16) ────┘                    ├→ Redis (cache + pub/sub WS)
                                                 └→ FCM (push na Android, gdy app zamknięta)
```
- **Backend Rust:** Axum + Tokio, SQLx (Postgres), `tower-http` (CORS, rate-limit, compression), `argon2` (hasła), JWT access (15 min) + refresh (30 dni, rotacja, revoke w DB), `validator`, `tracing`, WebSocket `/ws` z autoryzacją.
- **Frontend Web:** Next.js 16 (App Router, TypeScript, Tailwind, shadcn/ui), tylko dla roli `coach`. Edytor planów drag&drop, kalendarz, obecności, rekordy.
- **Android:** Kotlin, Jetpack Compose, MVVM + Hilt, Retrofit + OkHttp, DataStore (token), WorkManager (sync offline), FCM, Material 3.
- **Infra OCI:** 1 VM, Docker Compose: `api`, `web`, `postgres`, `redis`, `nginx` (reverse proxy + TLS Let's Encrypt), backup Postgres co noc na Object Storage / dysk.

## 3. Model danych (skrót)
- `users(id, email, password_hash, role: coach|athlete, name, created_at)`
- `athletes(id, user_id, coach_id, birth_date, bodyweight_kg, club)` — zawodnik należy do 1 trenera
- `exercises(id, name, category: snatch|clean_jerk|squat|pull|accessory, video_url?)` — rwanie, podrzut, przysiad, ciąg itd.
- `training_plans(id, coach_id, athlete_id, date, title, notes, status: draft|published)` — 1 plan = 1 dzień / 1 zawodnik
- `plan_items(id, plan_id, exercise_id, order, sets, reps, load_kg, load_pct_1rm, rest_s, notes)`
- `attendance(id, athlete_id, plan_id, date, status: present|absent|late|excused, marked_by, marked_at)` — obecność rejestruje trener na webie LUB zawodnik potwierdza w appce; źródło zapisane
- `workout_logs(id, athlete_id, plan_item_id, date, sets_done JSONB [{set, reps, load_kg, rpe, done}])`
- `personal_records(id, athlete_id, exercise_id, load_kg, date, source: log|manual, verified_by_coach bool)`
- `notifications(id, user_id, type, title, body, data JSONB, read_at, created_at)`

## 4. Zasada widoczności planu — twarda reguła backendu
To NIE jest tylko ukrywanie w UI. Backend zwraca zawodnikowi plan tylko, gdy wolno:
- **Dzień bieżący:** zawsze widoczny (od 00:00 do 23:59 czasu Europe/Warsaw).
- **Dzień następny:** widoczny **tylko wieczorem, od 18:00** dnia bieżącego.
- **Brak planu:** API zwraca `{"has_plan": false}` → appka pokazuje **"Brak zajęć"** — i na dziś, i wieczorem na jutro, dokładnie ten sam stan.
- Inne dni: `403 / 404` — zawodnik nie może podejrzeć planów na tydzień do przodu ani wstecz (historia wykonań tak, ale nie przyszłe plany).
- Trener widzi wszystko, bez ograniczeń.

**Decyzja do potwierdzenia:** wieczór = **18:00**. Propozycja domyślna, zmienna w `config.toml` / env `PLAN_NEXT_DAY_FROM=18:00`.

## 5. Funkcje — MVP
1. **Logowanie / role:** trener zakłada konta zawodników (propozycja domyślna — zawodnik dostaje login/hasło, zmienia przy pierwszym logowaniu). Alternatywa: rejestracja kodem trenera.
2. **Obecność:** trener oznacza na webie (lista na dziś), zawodnik widzi swoją obecność w appce.
3. **Edytor planów (web):** szablony, kopiowanie dnia/tygodnia, ćwiczenia z bazą, serie × powtórzenia × kg / %1RM, przerwy, notatki. Publikacja = zawodnik widzi wg reguły z pkt 4.
4. **Wykonanie (Android):** zawodnik odhacza serie, wpisuje kg / powtórzenia / RPE, zapis offline → sync.
5. **Rekordy życiowe:** auto-wykrywanie PR z logów + ręczne dodanie przez trenera (weryfikacja), tablica PR: rwanie / podrzut / dwubój.
6. **Powiadomienia realtime:** WS w aplikacji + FCM push. Zdarzenia: nowy plan na jutro (po 18:00), zmiana planu, przypomnienie o treningu, nowy PR, wiadomość trenera.

## 6. Bezpieczeństwo
- Argon2id, JWT + refresh rotation, HttpOnly cookies na webie / Secure Storage na Android.
- RBAC na każdym endpoincie: `athlete` widzi tylko swoje dane i tylko swojego trenera; `coach` tylko swoich zawodników.
- Rate-limit login (5/min/IP), walidacja wejścia, SQLx parametryzowane (brak SQL injection), CORS tylko dla domeny web + app, `X-Request-Id`, logi bez haseł/tokenów.
- TLS wszędzie, HSTS, nagłówki bezpieczeństwa w Nginx, backup + szyfrowanie dysku OCI.
- Audyt: `audit_log` dla zmian planów i obecności.

## 7. Optymalizacja / wydajność na 2 OCPU
- Postgres indeksy: `(athlete_id, date)` na planach/logach, connection pool 10-20.
- Redis cache planu dnia (TTL do północy), WS pub/sub zamiast pollingu.
- Rust release: `lto=true, codegen-units=1`, frontend `next build` standalone, obrazy Docker multi-stage.
- Android: paginacja logów, cache Room, sync tylko delta.

## 8. Kolejność budowy
1. Backend: auth + RBAC + modele + migracje + zasada widoczności + WS
2. Web trenera: edytor planów + obecności + zawodnicy
3. Android: plan dnia + logowanie ćwiczeń + PR + push
4. Deploy na OCI + testy E2E + backup

## 9. Otwarte decyzje (do 1 kliknięcia)
- Wieczór: 18:00 (domyślnie)
- Konta zawodników: zakłada trener
- Baza: PostgreSQL 16 + Redis 7
- Powiadomienia: WebSocket + FCM
