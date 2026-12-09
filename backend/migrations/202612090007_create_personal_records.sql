-- Rekordy życiowe: auto-wykrywanie z logów (source='log', bez weryfikacji)
-- lub ręczne dodanie przez trenera (source='manual', verified_by_coach).
CREATE TABLE personal_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    athlete_id UUID NOT NULL REFERENCES athletes (id) ON DELETE CASCADE,
    exercise_id UUID NOT NULL REFERENCES exercises (id) ON DELETE RESTRICT,
    load_kg DOUBLE PRECISION NOT NULL,
    date DATE NOT NULL,
    source TEXT NOT NULL DEFAULT 'log' CHECK (source IN ('log', 'manual')),
    verified_by_coach BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_records_athlete_exercise ON personal_records (athlete_id, exercise_id);
CREATE INDEX idx_records_athlete_date ON personal_records (athlete_id, date);
