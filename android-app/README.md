# Dwubój Olimpijski — aplikacja zawodnika (Android)

Tylko rola **athlete**. Trener **nie ma** aplikacji — trener korzysta wyłącznie
z wersji webowej (Next.js). Backend wymusza to po stronie serwera (RBAC);
aplikacja odrzuca też logowanie kontem trenera.

## Stack
Kotlin, Jetpack Compose + Material 3, MVVM + Hilt, Retrofit + kotlinx.serialization,
Room, DataStore, WorkManager, Navigation Compose, Firebase Cloud Messaging.

## Otwarcie w Android Studio
1. Otwórz folder `android-app/` (nie całe monorepo) jako projekt.
2. Android Studio pobierze Gradle + Android SDK (API 35, min SDK 26).
   Pierwsze otwarcie wymaga internetu (Gradle, zależności, `google-services`).
3. Dodaj plik `app/google-services.json` z konsoli Firebase dla pakietu
   `com.dwuboj.app` — bez niego build z pluginem `google-services` się nie powiedzie.
   Plik jest sekretny: nie commituj go (jest w `.gitignore`).
4. Uruchom: **Run > Run 'app'** na emulatorze lub telefonie.

## Adres backendu
- Debug (emulator): `http://10.0.2.2:8080/` — ustawiony w `app/build.gradle.kts`
  (`buildConfigField API_BASE_URL`). Na fizycznym telefonie wpisz IP/host VM
  zamiast `10.0.2.2`.
- Release: `https://api.TWOJA-DOMENA/` — **ustaw przed wydaniem** w
  `buildTypes.release` w `app/build.gradle.kts`.

Backend musi działać: `cd ../backend && cargo +nightly run` (albo na OCI).

## Ekrany (po polsku)
| Trasa | Ekran |
|---|---|
| `login` | Logowanie e-mailem i hasłem założonym przez trenera; przy pierwszym logowaniu wymuszona zmiana hasła (min. 8 znaków). |
| `plan` | Plan dnia: dziś zawsze; **jutro tylko od 18:00** (czas Europe/Warsaw). Przed 18:00 sekcja jutra w ogóle nie istnieje w UI, a aplikacja nie woła nawet endpointu. Brak planu = dokładnie **"Brak zajęć"** — i dziś, i wieczorem na jutro. |
| `log/{planItemId}/{date}` | Logowanie ćwiczenia: odhaczanie serii, kg / powtórzenia / RPE, zapis offline (Room) + sync WorkManager. |
| `records` | Rekordy życiowe: rwanie / podrzut / suma dwuboju, auto-PR wykrywany przez backend z logu. |
| `attendance` | Moja obecność (oznacza trener). |
| `profile` | Profil + wylogowanie. |

## Offline i sync
- Plan dnia i rekordy są cache'owane w Room — bez sieci widać ostatni plan.
- Log zapisuje się najpierw lokalnie (`pending_logs`), potem do API.
  Bez sieci zostaje w kolejce; `SyncWorker` wysyła go przy pierwszym
  połączeniu i okresowo co 6 h. Licznik zaległych logów widać na ekranie planu.

## Powiadomienia (FCM)
`fcm/MyFirebaseMessagingService.kt`: nowy plan, zmiana planu, nowy PR,
przypomnienie. Kanał `dwuboj_trening`. Uwaga: backend nie ma jeszcze
endpointu do rejestracji tokenu FCM — token jest zapisywany lokalnie
(`TODO` w `MyFirebaseMessagingService.onNewToken`); po dodaniu endpointu
`POST /athlete/fcm-token` wystarczy go tam wysłać.

## Testy
`app/src/test/.../PlanVisibilityTest.kt` — reguła 18:00 i budowanie base URL.
Uruchom w Android Studio: prawy klik na test > Run, albo `./gradlew testDebugUnitTest`.

## CI
Pierwsze kompilacje Androida robi GitHub Actions (`.github/workflows/android-apk.yml`
w repo): buduje APK jako artefakt. Lokalnie w tym środowisku nie ma Android SDK
ani Javy, więc kompilacji Gradle nie da się tu wykonać — zweryfikuj build
w Android Studio lub w Actions przed wydaniem.

## Struktura kodu
```
app/src/main/java/com/dwuboj/app/
  MainActivity.kt  DwubojApp.kt  navigation/NavGraph.kt
  di/AppModule.kt
  data/api/      ApiService.kt, RetrofitClient.kt, TokenManager.kt
  data/model/    Models.kt
  data/local/    AppDatabase.kt
  data/repository/Repositories.kt   (AuthRepository, PlanRepository)
  data/sync/     SyncWorker.kt
  fcm/           MyFirebaseMessagingService.kt
  ui/theme/      Theme.kt
  ui/components/ Common.kt          (LoadingBox, ErrorBox, NoTrainingBox)
  ui/login/      LoginScreen.kt, LoginViewModel.kt
  ui/plan/       PlanScreen.kt, PlanViewModel.kt, LogExerciseScreen.kt
  ui/records/    RecordsScreen.kt
  ui/attendance/ AttendanceScreen.kt
  ui/profile/    ProfileScreen.kt
```
