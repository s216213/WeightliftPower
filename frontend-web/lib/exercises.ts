// Baza ćwiczeń dwuboju — dokładnie seed z backendu
// (backend/migrations/202612090003_create_exercises.sql).
// Kategorie: snatch = rwanie, clean_jerk = podrzut, squat = przysiad,
// pull = ciąg, accessory = akcesoria.
import type { ExerciseCategory } from "./types";

export interface ExerciseDef {
  /** Stabilny klucz kliencki (slug). Prawdziwe UUID z bazy dopisuje
   *  `EXERCISE_ID_MAP` — patrz uwaga niżej. */
  slug: string;
  name: string;
  category: ExerciseCategory;
  description: string;
}

export const CATEGORY_LABELS: Record<ExerciseCategory, string> = {
  snatch: "Rwanie",
  clean_jerk: "Podrzut",
  squat: "Przysiad",
  pull: "Ciąg",
  accessory: "Akcesoria",
};

export const EXERCISES: ExerciseDef[] = [
  { slug: "rwanie", name: "Rwanie", category: "snatch", description: "Bój: rwanie pełne" },
  { slug: "rwanie-z-zawieszenia", name: "Rwanie z zawieszenia", category: "snatch", description: "Rwanie z hanga, powyżej kolan" },
  { slug: "rwanie-silowe", name: "Rwanie siłowe", category: "snatch", description: "Rwanie bez pełnego przysiadu" },
  { slug: "podrzut", name: "Podrzut", category: "clean_jerk", description: "Bój: zarzut + wyciskanie z klatki" },
  { slug: "zarzut", name: "Zarzut", category: "clean_jerk", description: "Clean — zarzut na klatkę" },
  { slug: "jerk", name: "Wyciskanie z klatki (jerk)", category: "clean_jerk", description: "Jerk z klatki piersiowej" },
  { slug: "przysiad-tyl", name: "Przysiad ze sztangą z tyłu", category: "squat", description: "Back squat" },
  { slug: "przysiad-przedni", name: "Przysiad przedni", category: "squat", description: "Front squat" },
  { slug: "przysiad-nad-glowa", name: "Przysiad ze sztangą nad głową", category: "squat", description: "Overhead squat" },
  { slug: "martwy-ciag", name: "Martwy ciąg", category: "pull", description: "Deadlift" },
  { slug: "ciag-rwaniowy", name: "Ciąg rwaniowy", category: "pull", description: "Snatch pull" },
  { slug: "ciag-podrzutowy", name: "Ciąg podrzutowy", category: "pull", description: "Clean pull" },
  { slug: "wioslowanie", name: "Wiosłowanie sztangą", category: "accessory", description: "Wzmacnianie pleców" },
  { slug: "wyciskanie-lezac", name: "Wyciskanie leżąc", category: "accessory", description: "Bench press" },
  { slug: "wyciskanie-zolnierskie", name: "Wyciskanie żołnierskie", category: "accessory", description: "Overhead press" },
  { slug: "podciaganie", name: "Podciąganie na drążku", category: "accessory", description: "Pull-up" },
  { slug: "plank", name: "Plank", category: "accessory", description: "Deska — stabilizacja tułowia" },
];

export function exerciseBySlug(slug: string): ExerciseDef | undefined {
  return EXERCISES.find((e) => e.slug === slug);
}

export function exerciseByName(name: string): ExerciseDef | undefined {
  return EXERCISES.find((e) => e.name === name);
}

/**
 * Mapowanie slug -> UUID ćwiczenia — OSTATECZNOŚĆ (fallback offline).
 *
 * Źródłem prawdy jest teraz GET /api/v1/coach/exercises: edytor i ekran
 * rekordów pobierają UUID z backendu (listExercises w lib/api.ts).
 * Ta mapa jest pusta i używana tylko, gdy backend nie odpowiada, a trener
 * i tak chce złożyć plan — wtedy zapis się nie uda i edytor pokaże błąd.
 * Nie wpisuj tu UUID ręcznie: po wdrożeniu backendu UUID przychodzą z API.
 */
export const EXERCISE_ID_MAP: Record<string, string> = {
  // Np. "rwanie": "00000000-0000-0000-0000-000000000000",
};

/** Zwraca UUID ćwiczenia, jeśli jest znany, inaczej null. */
export function exerciseUuid(slug: string): string | null {
  return EXERCISE_ID_MAP[slug] ?? null;
}

/**
 * UUID ćwiczenia z listy pobranej z backendu (GET /coach/exercises),
 * dopasowane po nazwie z seeda. Zwraca null, gdy listy nie ma / brak nazwy.
 */
export function exerciseUuidFromApi(
  slug: string,
  apiExercises: Array<{ id: string; name: string }> | null,
): string | null {
  if (!apiExercises) return null;
  const def = exerciseBySlug(slug);
  if (!def) return null;
  return apiExercises.find((e) => e.name === def.name)?.id ?? null;
}
