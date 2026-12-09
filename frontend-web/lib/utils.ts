/** Data w formacie YYYY-MM-DD w strefie Europe/Warsaw. */
export function todayWarsaw(): string {
  return new Intl.DateTimeFormat("en-CA", {
    timeZone: "Europe/Warsaw",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(new Date());
}

export function addDays(isoDate: string, days: number): string {
  const d = new Date(`${isoDate}T12:00:00`);
  d.setDate(d.getDate() + days);
  return d.toISOString().slice(0, 10);
}

/** "2026-12-09" -> "śr, 9 gru 2026" (pl-PL). */
export function formatDate(isoDate: string): string {
  const d = new Date(`${isoDate}T12:00:00`);
  return new Intl.DateTimeFormat("pl-PL", {
    weekday: "short",
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(d);
}

export function formatDateShort(isoDate: string): string {
  const d = new Date(`${isoDate}T12:00:00`);
  return new Intl.DateTimeFormat("pl-PL", { day: "numeric", month: "short" }).format(d);
}

export function weekdayShort(isoDate: string): string {
  const d = new Date(`${isoDate}T12:00:00`);
  return new Intl.DateTimeFormat("pl-PL", { weekday: "short" }).format(d);
}

export function formatKg(value: number | null | undefined): string {
  if (value == null) return "—";
  return `${value} kg`;
}

/** Obciążenie pozycji planu: "80 kg" albo "75% 1RM". */
export function formatLoad(item: {
  load_kg: number | null | undefined;
  load_pct_1rm: number | null | undefined;
}): string {
  if (item.load_kg != null) return `${item.load_kg} kg`;
  if (item.load_pct_1rm != null) return `${item.load_pct_1rm}% 1RM`;
  return "—";
}

export function formatSetsReps(item: {
  sets: number | null | undefined;
  reps: number | null | undefined;
}): string {
  if (item.sets != null && item.reps != null) return `${item.sets} × ${item.reps}`;
  if (item.sets != null) return `${item.sets} serie`;
  if (item.reps != null) return `${item.reps} powt.`;
  return "—";
}

/** Dekoduje payload JWT bez weryfikacji podpisu (tylko do odczytu roli/exp w UI). */
export function decodeJwt(token: string): { role?: string; exp?: number; sub?: string } | null {
  try {
    const [, payload] = token.split(".");
    if (!payload) return null;
    return JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/")));
  } catch {
    return null;
  }
}
