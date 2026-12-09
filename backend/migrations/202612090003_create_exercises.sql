-- Baza ćwiczeń dwuboju: rwanie, podrzut, przysiad, ciąg, akcesoria.
CREATE TYPE exercise_category AS ENUM ('snatch', 'clean_jerk', 'squat', 'pull', 'accessory');

CREATE TABLE exercises (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    category exercise_category NOT NULL,
    video_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Seed ćwiczeń dwuboju (rwanie, podrzut, przysiad, ciąg, akcesoria).
INSERT INTO exercises (name, category) VALUES
    ('Rwanie', 'snatch'),
    ('Rwanie z zawieszenia', 'snatch'),
    ('Rwanie siłowe', 'snatch'),
    ('Podrzut', 'clean_jerk'),
    ('Zarzut', 'clean_jerk'),
    ('Wyciskanie z klatki (jerk)', 'clean_jerk'),
    ('Przysiad ze sztangą z tyłu', 'squat'),
    ('Przysiad przedni', 'squat'),
    ('Przysiad ze sztangą nad głową', 'squat'),
    ('Martwy ciąg', 'pull'),
    ('Ciąg rwaniowy', 'pull'),
    ('Ciąg podrzutowy', 'pull'),
    ('Wiosłowanie sztangą', 'accessory'),
    ('Wyciskanie leżąc', 'accessory'),
    ('Wyciskanie żołnierskie', 'accessory'),
    ('Podciąganie na drążku', 'accessory'),
    ('Plank', 'accessory')
ON CONFLICT (name) DO NOTHING;
