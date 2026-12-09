-- Obecność: trener oznacza na webie; plan_id opcjonalne
-- (obecność można oznaczyć też bez planu na dany dzień).
CREATE TYPE attendance_status AS ENUM ('present', 'absent', 'late', 'excused');

CREATE TABLE attendance (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    athlete_id UUID NOT NULL REFERENCES athletes (id) ON DELETE CASCADE,
    plan_id UUID REFERENCES training_plans (id) ON DELETE SET NULL,
    date DATE NOT NULL,
    status attendance_status NOT NULL,
    marked_by UUID REFERENCES users (id) ON DELETE SET NULL,
    marked_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (athlete_id, date)
);

CREATE INDEX idx_attendance_athlete_date ON attendance (athlete_id, date);
