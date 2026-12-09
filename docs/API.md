# API v1 — skrót

Base: `https://api.TWOJA-DOMENA/api/v1` — Auth: `Authorization: Bearer <JWT>`, role w tokenie.

| Metoda | Endpoint | Rola | Opis |
|---|---|---|---|
| POST | /auth/login | — | login, zwraca access + refresh |
| POST | /auth/refresh | — | rotacja refresh |
| GET | /athlete/today-plan | athlete | plan na dziś, lub `{has_plan:false}` → "Brak zajęć" |
| GET | /athlete/next-plan | athlete | plan na jutro, tylko od 18:00, inaczej `{has_plan:false}` |
| POST | /athlete/logs | athlete | zapis wykonanych serii (kg, powt., RPE) |
| GET | /athlete/records | athlete | rekordy życiowe |
| GET | /athlete/attendance/me | athlete | moja obecność |
| GET | /coach/athletes | coach | zawodnicy trenera |
| GET | /coach/exercises?category= | coach | ćwiczenia z bazy (id, nazwa, kategoria, video_url) — UUID do planów i rekordów |
| POST | /coach/plans | coach | utwórz plan (edytor) |
| GET | /coach/plans/:id | coach | jeden plan z pozycjami (tylko własny) |
| PUT | /coach/plans/:id | coach | edytuj plan |
| GET | /coach/plans?athlete_id&date | coach | plany bez limitu widoczności |
| POST | /coach/attendance | coach | oznacz obecność |
| GET | /coach/attendance?date&athlete_id= | coach | obecności zawodników trenera |
| POST | /coach/records | coach | dodaj / zweryfikuj PR |
| GET | /coach/records?athlete_id= | coach | rekordy zawodników trenera |
| GET | /ws | obie | WebSocket, eventy: `plan_published`, `plan_updated`, `pr_new`, `reminder` |

Wszystkie endpointy `athlete/*` sprawdzają `athlete_id == token.sub`.
Wszystkie `coach/*` sprawdzają, czy zawodnik należy do tego trenera.
