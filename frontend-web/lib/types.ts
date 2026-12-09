// Typy dokładnie zgodne z DTO backendu (backend/src/models/mod.rs).
// Serde: enumy w snake_case / lowercase, daty jako "YYYY-MM-DD".

export type Role = "coach" | "athlete";
export type ExerciseCategory = "snatch" | "clean_jerk" | "squat" | "pull" | "accessory";
export type PlanStatus = "draft" | "published";
export type AttendanceStatus = "present" | "absent" | "late" | "excused";

export interface TokenResponse {
  access_token: string;
  refresh_token: string;
  token_type: string;
  expires_in: number;
  must_change_password: boolean;
  role: Role;
  user_id: string;
}

export interface Exercise {
  id: string;
  name: string;
  category: ExerciseCategory;
  video_url: string | null;
}

export interface Athlete {
  athlete_id: string;
  user_id: string;
  email: string;
  name: string;
  birth_date: string | null;
  bodyweight_kg: number | null;
  club: string | null;
  must_change_password: boolean;
}

export interface PlanItem {
  id: string;
  exercise_id: string;
  exercise_name: string | null;
  exercise_category: ExerciseCategory | null;
  sets: number | null;
  reps: number | null;
  load_kg: number | null;
  load_pct_1rm: number | null;
  rest_s: number | null;
  notes: string | null;
}

export interface Plan {
  id: string;
  athlete_id: string;
  date: string; // YYYY-MM-DD
  title: string;
  notes: string | null;
  status: PlanStatus;
  items: PlanItem[];
}

export interface PlanItemInput {
  exercise_id: string;
  sets?: number | null;
  reps?: number | null;
  load_kg?: number | null;
  load_pct_1rm?: number | null;
  rest_s?: number | null;
  notes?: string | null;
}

export interface CreatePlanRequest {
  athlete_id: string;
  date: string;
  title: string;
  notes?: string | null;
  status?: PlanStatus;
  items: PlanItemInput[];
}

export interface Attendance {
  id: string;
  athlete_id: string;
  plan_id: string | null;
  date: string;
  status: AttendanceStatus;
  marked_by: string | null;
  marked_at: string;
}

export interface PersonalRecord {
  id: string;
  athlete_id: string;
  exercise_id: string;
  load_kg: number;
  date: string;
  source: string;
  verified_by_coach: boolean;
  exercise_name: string | null;
}

export interface ApiErrorBody {
  error?: string;
  message?: string;
}
