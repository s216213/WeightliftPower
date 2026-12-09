# Dwubój — Panel Trenera (web)

Panel web **tylko dla trenera**. Zawodnik **nie ma** wersji web — korzysta
wyłącznie z aplikacji Android.

Stack: Next.js 16 (App Router), React 19, TypeScript, Tailwind CSS 4.
Backend: Rust/Axum, baza `/api/v1` (patrz `../docs/API.md`).

## Uruchomienie (dev)

```bash
cp .env.example .env.local   # NEXT_PUBLIC_API_URL=http://localhost:8080
npm install
npm run dev                  # http://localhost:3000
```

Wymagany działający backend (`../backend`, `cargo +nightly run` na porcie 8080).

## Produkcja (Oracle OCI, Docker)

```bash
docker build -t dwuboj-web .
docker run -p 3000:3000 -e NEXT_PUBLIC_API_URL=https://api.TWOJA-DOMENA dwuboj-web
```

Obraz używa `output: "standalone"` (`next.config.ts`). W `../infra/docker-compose.yml`
usługa `web` buduje ten katalog.

## Struktura

| Ścieżka | Co robi |
|---|---|
| `app/page.tsx` | Logowanie trenera + wymuszona zmiana hasła przy pierwszym logowaniu. Konto zawodnika jest tu blokowane czytelnym komunikatem. |
| `app/(coach)/layout.tsx` | Strażnik roli `coach` + nawigacja (Panel / Plany / Zawodnicy / Obecności / Rekordy). Uwaga: `(coach)` to grupa routingu — nie dodaje segmentu do URL, więc panel jest pod `/panel`, plany pod `/plany` itd. |
| `app/(coach)/panel/page.tsx` | Panel dnia: plany na dziś, liczba zawodników, reguła widoczności. |
| `app/(coach)/plany/page.tsx` | Lista planów, pasek 7 dni, filtr zawodnika, kopiowanie dnia na jutro, publikacja / szkic. |
| `app/(coach)/plany/nowy/page.tsx` | Nowy plan (POST /coach/plans). |
| `app/(coach)/plany/[id]/page.tsx` | Edycja planu (PUT /coach/plans/:id). |
| `components/PlanEditor.tsx` | Edytor: dodawanie/usuwanie ćwiczeń, kolejność (przeciąganie + strzałki), serie × powtórzenia × kg / %1RM, przerwa, notatki, szablony, zapis szkic/publikacja. |
| `app/(coach)/zawodnicy/page.tsx` | Lista zawodników + zakładanie konta zawodnika (POST /coach/athletes). |
| `app/(coach)/obecnosci/page.tsx` | Obecności na dziś: present / absent / late / excused (POST /coach/attendance). |
| `app/(coach)/rekordy/page.tsx` | Dodawanie/weryfikacja PR (POST /coach/records), tabela rwanie / podrzut / dwubój. |
| `lib/api.ts` | Klient API: `NEXT_PUBLIC_API_URL`, JWT access + refresh (401 → refresh → retry), `logout()`. |
| `lib/exercises.ts` | Baza 17 ćwiczeń (rwanie, podrzut, przysiad, ciąg, akcesoria) + mapa slug → UUID. |
| `lib/types.ts`, `lib/utils.ts` | Typy zgodne z DTO backendu; daty w Europe/Warsaw, formatowanie kg / %1RM. |

## Zasada widoczności planu

Trener widzi wszystkie plany bez limitu. Zawodnik w aplikacji Android widzi
plan tylko na dziś + od **18:00** plan na jutro; brak planu = „Brak zajęć”.
Reguła jest wymuszana w backendzie, nie w UI.

## Znane ograniczenia backendu (nie poprawione — frontend je obchodzi)

Backend MVP nie udostępnia jeszcze tych endpointów, więc frontend:

1. **Brak `GET /coach/exercises`** — `exercise_id` w planach/rekordach to UUID
   nadawany przy seedzie bazy. `lib/exercises.ts` trzyma katalog ćwiczeń po
   slugach; `EXERCISE_ID_MAP` trzeba uzupełnić UUID z bazy
   (`SELECT id, name FROM exercises`). Bez mapy edytor odmawia zapisu
   z czytelnym błędem zamiast wysyłać zły UUID. Przy edycji istniejącego
   planu UUID pochodzą z odpowiedzi `GET /coach/plans`, więc edycja działa.
2. **Brak `GET /coach/plans/:id`** — edycja pobiera plan listą
   (`GET /coach/plans`) i wybiera po id. Zmiana zawodnika/daty w PUT nie jest
   wspierana przez backend — edycja zmienia tytuł, notatki, status i ćwiczenia.
3. **Brak `GET /coach/records` i `GET /coach/attendance`** — strona rekordów
   zapisuje dodane PR także w localStorage przeglądarki trenera, a strona
   obecności trzyma oznaczenia w stanie strony. Pełna historia PR i obecności
   zawodnika jest dostępna w aplikacji Android (`GET /athlete/records`,
   `GET /athlete/attendance/me`).

Gdy backend doda te trzy endpointy, frontend wymaga tylko: wypełnienia
`EXERCISE_ID_MAP` (albo podmiany na fetch), `getPlanById` na bezpośredni GET
oraz pobrania list rekordów/obecności z API zamiast localStorage/stanu strony.

## Bezpieczeństwo

- Tylko rola `coach` (sprawdzana w layout + w JWT; backend egzekwuje RBAC).
- Tokeny w localStorage (backend wydaje Bearer; docelowo HttpOnly cookies).
- Brak logowania tokenów; 401 → refresh → retry → wylogowanie.
