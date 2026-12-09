// Klient API backendu (Rust/Axum, /api/v1) dla panelu trenera.
// - base URL z NEXT_PUBLIC_API_URL (domyślnie http://localhost:8080)
// - JWT access (15 min) + refresh (30 dni, rotacja) — tokeny w localStorage.
//   Docelowo HttpOnly cookies; backend dziś wydaje Bearer, więc tokeny
//   trzymamy w localStorage i NIGDY nie logujemy ich ani nie wysyłamy
//   nigdzie poza backend.
// - 401 -> jedna próba odświeżenia tokenu i powtórzenie żądania;
//   jeśli refresh też padnie -> wylogowanie i powrót na / (logowanie).
import type {
  ApiErrorBody,
  Athlete,
  Attendance,
  AttendanceStatus,
  CreatePlanRequest,
  Exercise,
  ExerciseCategory,
  PersonalRecord,
  Plan,
  PlanStatus,
  TokenResponse,
} from "./types";

export const API_URL =
  process.env.NEXT_PUBLIC_API_URL?.replace(/\/$/, "") || "http://localhost:8080";

const ACCESS_KEY = "dwuboj.access_token";
const REFRESH_KEY = "dwuboj.refresh_token";
const ROLE_KEY = "dwuboj.role";

export class ApiError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

function isBrowser(): boolean {
  return typeof window !== "undefined";
}

export function getAccessToken(): string | null {
  return isBrowser() ? localStorage.getItem(ACCESS_KEY) : null;
}

export function getRole(): string | null {
  return isBrowser() ? localStorage.getItem(ROLE_KEY) : null;
}

export function isLoggedIn(): boolean {
  return Boolean(getAccessToken());
}

export function saveTokens(tokens: TokenResponse): void {
  if (!isBrowser()) return;
  localStorage.setItem(ACCESS_KEY, tokens.access_token);
  localStorage.setItem(REFRESH_KEY, tokens.refresh_token);
  localStorage.setItem(ROLE_KEY, tokens.role);
}

export function clearTokens(): void {
  if (!isBrowser()) return;
  localStorage.removeItem(ACCESS_KEY);
  localStorage.removeItem(REFRESH_KEY);
  localStorage.removeItem(ROLE_KEY);
}

export function logout(): void {
  clearTokens();
  if (isBrowser()) window.location.href = "/";
}

async function readError(res: Response): Promise<string> {
  try {
    const body = (await res.json()) as ApiErrorBody;
    return body.error || body.message || `Błąd ${res.status}`;
  } catch {
    return `Błąd ${res.status}`;
  }
}

async function refreshAccessToken(): Promise<boolean> {
  if (!isBrowser()) return false;
  const refreshToken = localStorage.getItem(REFRESH_KEY);
  if (!refreshToken) return false;
  try {
    const res = await fetch(`${API_URL}/api/v1/auth/refresh`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ refresh_token: refreshToken }),
    });
    if (!res.ok) return false;
    const tokens = (await res.json()) as TokenResponse;
    saveTokens(tokens);
    return true;
  } catch {
    return false;
  }
}

/** fetch z Authorization: Bearer + automatycznym refresh przy 401. */
export async function apiFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
  const doFetch = async (): Promise<Response> => {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      ...(init.headers as Record<string, string> | undefined),
    };
    const token = getAccessToken();
    if (token) headers.Authorization = `Bearer ${token}`;
    return fetch(`${API_URL}/api/v1${path}`, { ...init, headers });
  };

  let res = await doFetch();
  if (res.status === 401) {
    // Jedna próba refreshu, potem powtórzenie żądania.
    const refreshed = await refreshAccessToken();
    if (refreshed) {
      res = await doFetch();
    } else {
      clearTokens();
      if (isBrowser()) window.location.href = "/";
      throw new ApiError(401, "Sesja wygasła — zaloguj się ponownie.");
    }
  }
  if (!res.ok) throw new ApiError(res.status, await readError(res));
  if (res.status === 204) return undefined as T;
  return (await res.json()) as T;
}

// ---------------------------------------------------------------------------
// Auth
// ---------------------------------------------------------------------------

export async function login(email: string, password: string): Promise<TokenResponse> {
  const res = await fetch(`${API_URL}/api/v1/auth/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email, password }),
  });
  if (!res.ok) throw new ApiError(res.status, await readError(res));
  const tokens = (await res.json()) as TokenResponse;
  saveTokens(tokens);
  return tokens;
}

export async function changePassword(
  currentPassword: string,
  newPassword: string,
): Promise<void> {
  await apiFetch("/auth/change-password", {
    method: "POST",
    body: JSON.stringify({ current_password: currentPassword, new_password: newPassword }),
  });
}

// ---------------------------------------------------------------------------
// Zawodnicy (trener zakłada konta)
// ---------------------------------------------------------------------------

export interface CreateAthleteInput {
  email: string;
  password: string;
  name: string;
  birth_date?: string | null;
  bodyweight_kg?: number | null;
  club?: string | null;
}

export async function listAthletes(): Promise<Athlete[]> {
  return apiFetch<Athlete[]>("/coach/athletes");
}

export async function createAthlete(input: CreateAthleteInput): Promise<Athlete> {
  return apiFetch<Athlete>("/coach/athletes", {
    method: "POST",
    body: JSON.stringify(input),
  });
}

// ---------------------------------------------------------------------------
// Ćwiczenia — GET /coach/exercises (UUID z bazy, źródło prawdy).
// ---------------------------------------------------------------------------

export async function listExercises(category?: ExerciseCategory): Promise<Exercise[]> {
  const suffix = category ? `?category=${category}` : "";
  return apiFetch<Exercise[]>(`/coach/exercises${suffix}`);
}

// ---------------------------------------------------------------------------
// Plany treningowe
// ---------------------------------------------------------------------------

export async function listPlans(params?: {
  athlete_id?: string;
  date?: string;
}): Promise<Plan[]> {
  const q = new URLSearchParams();
  if (params?.athlete_id) q.set("athlete_id", params.athlete_id);
  if (params?.date) q.set("date", params.date);
  const suffix = q.toString() ? `?${q.toString()}` : "";
  return apiFetch<Plan[]>(`/coach/plans${suffix}`);
}

/** GET /coach/plans/:id — jeden plan z pozycjami. */
export async function getPlanById(id: string): Promise<Plan | null> {
  try {
    return await apiFetch<Plan>(`/coach/plans/${id}`);
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) return null;
    throw err;
  }
}

export async function createPlan(input: CreatePlanRequest): Promise<Plan> {
  return apiFetch<Plan>("/coach/plans", {
    method: "POST",
    body: JSON.stringify(input),
  });
}

export async function updatePlan(
  id: string,
  input: { title?: string; notes?: string | null; status?: PlanStatus; items?: CreatePlanRequest["items"] },
): Promise<Plan> {
  return apiFetch<Plan>(`/coach/plans/${id}`, {
    method: "PUT",
    body: JSON.stringify(input),
  });
}

export async function publishPlan(id: string): Promise<Plan> {
  return updatePlan(id, { status: "published" });
}

export async function unpublishPlan(id: string): Promise<Plan> {
  return updatePlan(id, { status: "draft" });
}

// ---------------------------------------------------------------------------
// Obecności
// ---------------------------------------------------------------------------

export async function listAttendance(params?: {
  athlete_id?: string;
  date?: string;
}): Promise<Attendance[]> {
  const q = new URLSearchParams();
  if (params?.athlete_id) q.set("athlete_id", params.athlete_id);
  if (params?.date) q.set("date", params.date);
  const suffix = q.toString() ? `?${q.toString()}` : "";
  return apiFetch<Attendance[]>(`/coach/attendance${suffix}`);
}

export async function markAttendance(input: {
  athlete_id: string;
  plan_id?: string | null;
  date: string;
  status: AttendanceStatus;
}): Promise<Attendance> {
  return apiFetch<Attendance>("/coach/attendance", {
    method: "POST",
    body: JSON.stringify(input),
  });
}

// ---------------------------------------------------------------------------
// Rekordy życiowe
// ---------------------------------------------------------------------------

export async function listRecords(athlete_id?: string): Promise<PersonalRecord[]> {
  const suffix = athlete_id ? `?athlete_id=${athlete_id}` : "";
  return apiFetch<PersonalRecord[]>(`/coach/records${suffix}`);
}

export async function createRecord(input: {
  athlete_id: string;
  exercise_id: string;
  load_kg: number;
  date?: string;
  verified: boolean;
}): Promise<PersonalRecord> {
  return apiFetch<PersonalRecord>("/coach/records", {
    method: "POST",
    body: JSON.stringify(input),
  });
}

export const ATTENDANCE_LABELS: Record<AttendanceStatus, string> = {
  present: "Obecny",
  absent: "Nieobecny",
  late: "Spóźniony",
  excused: "Usprawiedliwiony",
};

export const ATTENDANCE_ORDER: AttendanceStatus[] = ["present", "late", "absent", "excused"];
