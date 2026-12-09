-- Plany treningowe: 1 plan = 1 dzień / 1 zawodnik.
CREATE TYPE plan_status AS ENUM ('draft', 'published');

CREATE TABLE training_plans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    coach_id UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    athlete_id UUID NOT NULL REFERENCES athletes (id) ON DELETE CASCADE,
    date DATE NOT NULL,
    title TEXT NOT NULL,
    notes TEXT,
    status plan_status NOT NULL DEFAULT 'draft',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (athlete_id, date)
);

-- Indeks (athlete_id, date) — najczęstsze zapytanie: plan zawodnika na dzień.
CREATE INDEX idx_plans_athlete_date ON training_plans (athlete_id, date);

CREATE TABLE plan_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    plan_id UUID NOT NULL REFERENCES training_plans (id) ON DELETE CASCADE,
    exercise_id UUID NOT NULL REFERENCES exercises (id) ON DELETE RESTRICT,
    "order" INTEGER NOT NULL DEFAULT 0,
    sets INTEGER,
    reps INTEGER,
    load_kg DOUBLE PRECISION,
    load_pct_1rm DOUBLE PRECISION,
    rest_s INTEGER,
    notes TEXT
);

CREATE INDEX idx_plan_items_plan ON plan_items (plan_id, "order");
