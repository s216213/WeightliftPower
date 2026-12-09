-- Użytkownicy: trenerzy i zawodnicy. Rola w DB (RBAC wymusza backend).
CREATE TYPE user_role AS ENUM ('coach', 'athlete');

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role user_role NOT NULL,
    name TEXT NOT NULL,
    -- Zawodnik musi zmienić hasło przy pierwszym logowaniu (konto zakłada trener).
    must_change_password BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_users_email ON users (email);
