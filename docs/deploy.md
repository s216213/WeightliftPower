# Deploy na Oracle OCI VM — od początku do końca

Platforma: Rust backend (Axum, port 8080) + Next.js 16 web trenera (port 3000)
+ PostgreSQL 16 + Redis 7 + Nginx (reverse proxy, TLS). Android łączy się
bezpośrednio z API pod `https://api.TWOJA-DOMENA/api/v1`.

Docelowa maszyna: **2 OCPU / 12 GB RAM / 200 GB dysku**, Ubuntu 24.04.
Całość działa w Docker Compose (`infra/docker-compose.yml`).

> Uwaga: ten plik opisuje deploy z repozytorium GitHub
> `s216213/WeightliftPower` (branch `main`). Jeśli push do GitHub jest
> zablokowany, sklonowanie z GitHub nie zadziała — wtedy skopiuj katalog
> projektu na VM przez `scp -r` z maszyny lokalnej i wróć do kroku 5.

## 0. Co trzeba mieć przed startem

- Konto Oracle Cloud (OCI) z aktywnym tenancy.
- Domenę, np. `dwuboj.pl` (rejestrator dowolny) — bez niej działa tylko IP,
  ale bez TLS i bez poprawnego CORS dla Androida.
- Klucz SSH (lokalnie): `ssh-keygen -t ed25519 -C "dwuboj"` — klucz publiczny
  `~/.ssh/id_ed25519.pub` będzie potrzebny przy tworzeniu VM.
- Hasła/sekrety wygenerowane lokalnie, np. `openssl rand -hex 32`.

## 1. Sieć w OCI (VCN, subnet, reguły)

W konsoli OCI: Networking → Virtual Cloud Networks → Create VCN
(nazwa np. `dwuboj-vcn`, CIDR `10.0.0.0/16`, utwórz też public subnet
`10.0.0.0/24` i Internet Gateway).

W Security List dla subnetu dodaj reguły **ingress** (źródło `0.0.0.0/0`):

| Port | Protokół | Do czego |
| --- | --- | --- |
| 22 | TCP | SSH |
| 80 | TCP | HTTP (Let's Encrypt + przekierowanie na HTTPS) |
| 443 | TCP | HTTPS (web + API) |

Egress: zostaw `0.0.0.0/0` (wszystko wychodzące). Bez tego VM nie pobierze
obrazów Dockera ani pakietów.

## 2. Utworzenie VM

Compute → Instances → Create Instance:

- Nazwa: `dwuboj-vm`, compartment: Twój.
- Image: **Ubuntu 24.04** (Canonical).
- Shape: **VM.Standard.A1.Flex** (Ampere ARM, najtańsza) albo
  **VM.Standard.E2.1.Micro / E4.Flex** — ustaw **2 OCPU, 12 GB RAM**.
- Networking: VCN z kroku 1, subnet publiczny, **Assign a public IPv4 address: tak**.
- Boot volume: **200 GB**.
- SSH: wklej klucz publiczny z kroku 0 (Add SSH keys → Paste public key).
- Create. Zapisz **public IP** maszyny, np. `130.61.x.x`.

## 3. Pierwsze logowanie i Docker

```bash
ssh -i ~/.ssh/id_ed25519 ubuntu@130.61.x.x
sudo apt update && sudo apt upgrade -y
sudo apt install -y ca-certificates curl git ufw

# Docker — oficjalny repozytoriowy sposób
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] \
  https://download.docker.com/linux/ubuntu $(. /etc/os-release && echo $VERSION_CODENAME) stable" \
  | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null
sudo apt update && sudo apt install -y docker-ce docker-ce-cli containerd.io docker-compose-plugin
sudo usermod -aG docker ubuntu
# Wyloguj się i zaloguj ponownie, żeby grupa docker zadziałała
docker --version && docker compose version
```

Firewall na VM (OCI Security List jest główną zaporą, to jest druga warstwa):

```bash
sudo ufw allow 22/tcp && sudo ufw allow 80/tcp && sudo ufw allow 443/tcp
sudo ufw --force enable
```

## 4. DNS

U rejestratora domeny dodaj rekordy A (na public IP z kroku 2):

| Host | Wartość |
| --- | --- |
| `dwuboj.pl` (albo `@`) | `130.61.x.x` |
| `api` (`api.dwuboj.pl`) | `130.61.x.x` |

Odczekaj, aż `dig +short dwuboj.pl` i `dig +short api.dwuboj.pl` zwrócą IP VM.
Bez działającego DNS Let's Encrypt nie wyda certyfikatu.

## 5. Kod na VM

```bash
cd ~
git clone https://github.com/s216213/WeightliftPower.git dwuboj
cd dwuboj
git checkout main
```

## 6. Sekrety i konfiguracja (najważniejszy krok)

W katalogu `infra/` utwórz plik `.env` (nigdy nie commituj go do repo —
jest w `.gitignore`):

```bash
cd ~/dwuboj/infra
cat > .env <<'EOF'
POSTGRES_PASSWORD=<dlugie-losowe-haslo-do-bazy>
JWT_SECRET=<dlugie-losowe-min-32-znaki>
EOF
chmod 600 .env
```

Generowanie sekretów (każdy osobno, wklej wynik do `.env`):

```bash
openssl rand -hex 32
```

Następnie **dwie poprawki w `infra/docker-compose.yml`** (placeholdery
z repo, bez nich deploy nie zadziała poprawnie):

1. Serwis `web` — zmień `NEXT_PUBLIC_API_URL: https://api.TWOJA-DOMENA`
   na `https://api.dwuboj.pl` (Twoja prawdziwa domena API).
2. Serwis `api` — dopisz do `environment`:
   `ALLOWED_ORIGINS: https://dwuboj.pl` (domena web trenera).
   Bez tego przeglądarka zablokuje zapytania do API (CORS).

Pierwszy trener: backend przy starcie seeduje konto trenera z
`SEED_COACH_EMAIL` / `SEED_COACH_PASSWORD` (patrz `backend/.env.example`),
jeśli taki użytkownik jeszcze nie istnieje. Po pierwszym zalogowaniu
zmień hasło i usuń seed ze zmiennych środowiskowych.

Android: w `android-app` ustaw `API_BASE_URL` na
`https://api.dwuboj.pl/api/v1` przed zbudowaniem wersji release.

## 7. Nginx

Plik `infra/nginx.conf` jest już w repo. Odwraca ruch:

- `https://dwuboj.pl/` → `web:3000` (Next.js)
- `https://api.dwuboj.pl/` → `api:8080` (Rust), w tym WebSocket `/ws`
  (nagłówki `Upgrade` / `Connection: upgrade`)
- nagłówki bezpieczeństwa, limit rozmiaru body 10 MB.

Na start (przed TLS) Nginx słucha tylko na porcie 80 — po wydaniu
certyfikatu przełącz go na 443 (krok 9).

## 8. Pierwsze uruchomienie (jeszcze bez TLS)

```bash
cd ~/dwuboj/infra
docker compose up -d --build
docker compose ps
docker compose logs -f api
```

Backend przy starcie **sam wykonuje migracje** (`backend/migrations/`,
10 migracji) — nie trzeba ich odpalać ręcznie. Sprawdź w logach
`listening on 0.0.0.0:8080` i brak błędów połączenia z Postgresem.

Weryfikacja:

```bash
curl -i http://130.61.x.x/health          # przez Nginx: 200 (po starcie kontenerów)
curl -i http://localhost:8080/health     # bezpośrednio do API na VM
curl -i http://localhost:3000/           # web trenera
docker compose logs web | tail -20
```

Jeśli `curl http://130.61.x.x/` zwraca stronę logowania trenera — web działa.

## 9. TLS — Let's Encrypt (Certbot na hoście)

```bash
sudo apt install -y certbot
# Zatrzymaj Nginx na czas wydania certyfikatu (port 80 musi być wolny)
cd ~/dwuboj/infra && docker compose stop nginx
sudo certbot certonly --standalone -d dwuboj.pl -d api.dwuboj.pl \
  --agree-tos -m twoj@email.pl --non-interactive
docker compose start nginx
```

Następnie w `infra/nginx.conf` odkomentuj/uzupełnij sekcję 443
(certyfikaty są w `/etc/letsencrypt/live/dwuboj.pl/`), a w
`infra/docker-compose.yml` dopisz do serwisu `nginx` wolumen:

```yaml
volumes:
  - ./nginx.conf:/etc/nginx/nginx.conf:ro
  - /etc/letsencrypt:/etc/letsencrypt:ro
```

i zrestartuj: `docker compose up -d --force-recreate nginx`.

Odnawianie (certyfikat ważny 90 dni) — cron na VM:

```bash
# crontab -e
0 3 * * * certbot renew --quiet --deploy-hook "cd ~/dwuboj/infra && docker compose restart nginx"
```

Weryfikacja po TLS: `https://dwuboj.pl/` (logowanie trenera),
`https://api.dwuboj.pl/health` → `200`.

## 10. Aktualizacja aplikacji

```bash
cd ~/dwuboj
git pull origin main
cd infra
docker compose up -d --build
docker compose logs -f api web
```

Migracje bazy wykonują się same przy starcie nowego API. Rollback:
`git checkout <poprzedni-commit>` + `docker compose up -d --build`.

## 11. Backup bazy

```bash
# Ręczny zrzut
docker compose exec -T postgres pg_dump -U dwuboj dwuboj > ~/backup-dwuboj-$(date +%F).sql
# Odtworzenie
cat ~/backup-dwuboj-YYYY-MM-DD.sql | docker compose exec -T postgres psql -U dwuboj -d dwuboj
```

Automatycznie: dodaj do crontab (codziennie 02:00, przechowuj 7 dni):

```bash
0 2 * * * docker compose -f ~/dwuboj/infra/docker-compose.yml exec -T postgres pg_dump -U dwuboj dwuboj > ~/backups/dwuboj-$(date +\%F).sql && find ~/backups -name 'dwuboj-*.sql' -mtime +7 -delete
```

## 12. Co sprawdzić po deployu (checklista)

- [ ] `https://dwuboj.pl/` — logowanie trenera działa
- [ ] `https://api.dwuboj.pl/health` — 200
- [ ] Logowanie zawodnika w Androidzie na `https://api.dwuboj.pl/api/v1`
- [ ] Plan na dziś widoczny, plan na jutro dopiero od 18:00
- [ ] `docker compose ps` — wszystkie 5 kontenerów `Up`
- [ ] Certyfikat TLS ważny, odnowienie w cronie
- [ ] Backup bazy działa (przywróć testowo na kopii, nie na produkcji)
- [ ] Hasło seed-trenera zmienione, `SEED_COACH_*` usunięte
- [ ] `ufw status` — otwarte tylko 22/80/443

## 13. Typowe problemy

| Objaw | Przyczyna / naprawa |
| --- | --- |
| `curl` do domeny nie odpowiada, a do IP tak | DNS jeszcze się nie rozpropagował albo zły rekord A (krok 4) |
| `502 Bad Gateway` z Nginx | `api`/`web` nie wstały — `docker compose logs api web` |
| API: `connection refused` do Postgresa | zły `POSTGRES_PASSWORD` w `.env` albo `pgdata` z poprzedniego hasła — usuń wolumen tylko przy pustej bazie: `docker compose down -v` (kasuje dane!) |
| Błąd CORS w przeglądarce | brak/źle ustawione `ALLOWED_ORIGINS` (krok 6, punkt 2) |
| Certbot: `Failed to verify` | port 80 zablokowany w OCI Security List albo Nginx nadal działał podczas `--standalone` |
| VM nie odpowiada na SSH | Security List bez portu 22 albo zły klucz — sprawdź w konsoli OCI |
| Brak miejsca na dysku | `docker system prune -a` (usuwa nieużywane obrazy) + sprawdź `df -h` |
