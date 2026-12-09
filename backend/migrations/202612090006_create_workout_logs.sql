-- Logi wykonania: serie odhaczone przez zawodnika (kg, powt., RPE).
-- sets_done JSONB: [{set, reps, load_kg, rpe, done}].
CREATE TABLE workout_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    athlete_id UUID NOT NULL REFERENCES athletes (id) ON DELETE CASCADE,
    plan_item_id UUID NOT NULL REFERENCES plan_items (id) ON DELETE CASCADE,
    date DATE NOT NULL,
    sets_done JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (athlete_id, plan_item_id, date)
);

CREATE INDEX idx_logs_athlete_date ON workout_logs (athlete_id, date);
CREATE INDEX idx_logs_plan_item ON workout_logs (plan_item_id);
