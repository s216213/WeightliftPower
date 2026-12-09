-- Zawodnik należy do dokładnie 1 trenera (coach_id).
CREATE TABLE athletes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL UNIQUE REFERENCES users (id) ON DELETE CASCADE,
    coach_id UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    birth_date DATE,
    bodyweight_kg DOUBLE PRECISION,
    club TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_athletes_coach ON athletes (coach_id);
