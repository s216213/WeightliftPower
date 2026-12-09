// Rekordy życiowe: dodawanie / weryfikacja PR (POST /coach/records)
// + tabela najlepszych wyników: rwanie, podrzut i dwubój (suma).
//
// Lista PR pochodzi z backendu (GET /coach/records). Tylko gdy backend
// nie odpowiada, pokazujemy rekordy zapisane lokalnie w przeglądarce
// trenera (klucz dwuboj.coach_records) — to fallback, nie źródło prawdy.
"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { ApiError, createRecord, listAthletes, listExercises, listRecords } from "@/lib/api";
import type { Athlete, Exercise, PersonalRecord } from "@/lib/types";
import { EXERCISES, exerciseBySlug, exerciseUuid, exerciseUuidFromApi } from "@/lib/exercises";
import { Badge, Button, Card, EmptyState, ErrorBox, Field, PageHeader, Spinner, inputCls } from "@/components/ui";
import { todayWarsaw } from "@/lib/utils";

interface LocalRecord {
  id: string;
  athlete_id: string;
  athlete_name: string;
  exercise_slug: string;
  exercise_name: string;
  load_kg: number;
  date: string;
  verified: boolean;
}

/** Jednolity wiersz do wyświetlenia — z API albo z fallbacku lokalnego. */
interface RecordView {
  id: string;
  athlete_id: string;
  athlete_name: string;
  exercise_name: string;
  load_kg: number;
  date: string;
  verified: boolean;
}

const STORAGE_KEY = "dwuboj.coach_records";

function loadLocal(): LocalRecord[] {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]") as LocalRecord[];
  } catch {
    return [];
  }
}

export default function RecordsPage() {
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [apiRecords, setApiRecords] = useState<PersonalRecord[] | null>(null);
  const [localRecords, setLocalRecords] = useState<LocalRecord[]>([]);
  const [exercises, setExercises] = useState<Exercise[] | null>(null);
  const [athleteId, setAthleteId] = useState("");
  const [exerciseSlug, setExerciseSlug] = useState("rwanie");
  const [loadKg, setLoadKg] = useState("");
  const [date, setDate] = useState(todayWarsaw());
  const [verified, setVerified] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const refreshRecords = useCallback(async () => {
    try {
      setApiRecords(await listRecords());
    } catch {
      // Backend nie odpowiada — fallback lokalny.
      setApiRecords(null);
      setLocalRecords(loadLocal());
    }
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const [a, ex] = await Promise.all([
          listAthletes(),
          listExercises().catch(() => null),
        ]);
        setAthletes(a);
        setExercises(ex);
        if (a[0]) setAthleteId(a[0].athlete_id);
        await refreshRecords();
      } catch (err) {
        setError(err instanceof ApiError ? err.message : "Nie udało się pobrać zawodników.");
      } finally {
        setLoading(false);
      }
    })();
  }, [refreshRecords]);

  const persistLocal = useCallback((next: LocalRecord[]) => {
    setLocalRecords(next);
    localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
  }, []);

  /** Widok: z API (nazwisko zawodnika z listy) albo z fallbacku lokalnego. */
  const records: RecordView[] = useMemo(() => {
    if (apiRecords) {
      return apiRecords.map((r) => ({
        id: r.id,
        athlete_id: r.athlete_id,
        athlete_name: athletes.find((a) => a.athlete_id === r.athlete_id)?.name ?? "",
        exercise_name: r.exercise_name ?? "",
        load_kg: r.load_kg,
        date: r.date,
        verified: r.verified_by_coach,
      }));
    }
    return localRecords.map((r) => ({
      id: r.id,
      athlete_id: r.athlete_id,
      athlete_name: r.athlete_name,
      exercise_name: r.exercise_name,
      load_kg: r.load_kg,
      date: r.date,
      verified: r.verified,
    }));
  }, [apiRecords, localRecords, athletes]);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    const kg = parseFloat(loadKg);
    if (!athleteId) return setError("Wybierz zawodnika.");
    if (Number.isNaN(kg) || kg <= 0) return setError("Podaj obciążenie w kg (większe od 0).");
    const def = exerciseBySlug(exerciseSlug);
    if (!def) return setError("Wybierz ćwiczenie.");
    // UUID ćwiczenia z backendu (GET /coach/exercises); statyczna mapa
    // to ostateczność, gdy API ćwiczeń nie odpowiada.
    const uuid = exerciseUuidFromApi(exerciseSlug, exercises) ?? exerciseUuid(exerciseSlug);
    setSaving(true);
    try {
      if (uuid) {
        await createRecord({ athlete_id: athleteId, exercise_id: uuid, load_kg: kg, date, verified });
        await refreshRecords();
      } else {
        setError(
          "Uwaga: rekord zapisany tylko lokalnie — backend (GET /coach/exercises) nie zwrócił UUID ćwiczenia. " +
            "Sprawdź, czy API działa.",
        );
      }
      const athlete = athletes.find((a) => a.athlete_id === athleteId);
      // Kopia lokalna jako fallback na wypadek awarii backendu.
      persistLocal([
        {
          id: `${Date.now()}`,
          athlete_id: athleteId,
          athlete_name: athlete?.name ?? "",
          exercise_slug: exerciseSlug,
          exercise_name: def.name,
          load_kg: kg,
          date,
          verified,
        },
        ...localRecords,
      ]);
      setLoadKg("");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zapisać rekordu.");
    } finally {
      setSaving(false);
    }
  }

  // Najlepszy wynik na zawodnika i ćwiczenie + dwubój (rwanie + podrzut).
  const bestByAthlete = useMemo(() => {
    const map = new Map<string, { snatch: number | null; cleanJerk: number | null }>();
    for (const r of records) {
      const cur = map.get(r.athlete_id) ?? { snatch: null, cleanJerk: null };
      if (r.exercise_name === "Rwanie") cur.snatch = Math.max(cur.snatch ?? 0, r.load_kg);
      if (r.exercise_name === "Podrzut") cur.cleanJerk = Math.max(cur.cleanJerk ?? 0, r.load_kg);
      map.set(r.athlete_id, cur);
    }
    return map;
  }, [records]);

  if (loading) return <Spinner />;

  return (
    <>
      <PageHeader
        title="Rekordy życiowe"
        subtitle="Dodawaj i weryfikuj rekordy zawodników. Dwubój = rwanie + podrzut."
      />
      <ErrorBox message={error} />
      {apiRecords === null && (
        <p className="mb-4 rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-sm text-amber-200">
          Backend nie odpowiada — pokazuję rekordy zapisane lokalnie w tej przeglądarce (GET /coach/records niedostępny).
        </p>
      )}

      <div className="grid gap-6 lg:grid-cols-5">
        <Card className="lg:col-span-2">
          <h2 className="mb-4 text-lg font-bold">Dodaj rekord</h2>
          <form onSubmit={onSubmit} className="space-y-4">
            <Field label="Zawodnik">
              <select className={inputCls} value={athleteId} onChange={(e) => setAthleteId(e.target.value)}>
                {athletes.map((a) => (
                  <option key={a.athlete_id} value={a.athlete_id}>
                    {a.name}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="Ćwiczenie">
              <select className={inputCls} value={exerciseSlug} onChange={(e) => setExerciseSlug(e.target.value)}>
                {EXERCISES.map((e) => (
                  <option key={e.slug} value={e.slug}>
                    {e.name}
                  </option>
                ))}
              </select>
            </Field>
            <div className="grid grid-cols-2 gap-4">
              <Field label="Obciążenie (kg)">
                <input type="number" step="0.5" min={0} className={inputCls} value={loadKg} onChange={(e) => setLoadKg(e.target.value)} placeholder="np. 120" required />
              </Field>
              <Field label="Data">
                <input type="date" className={inputCls} value={date} onChange={(e) => setDate(e.target.value)} />
              </Field>
            </div>
            <label className="flex items-center gap-2 text-sm">
              <input type="checkbox" checked={verified} onChange={(e) => setVerified(e.target.checked)} className="h-4 w-4 accent-[#d4f542]" />
              Zweryfikowany przez trenera
            </label>
            <Button type="submit" disabled={saving} className="w-full">
              {saving ? "Zapisywanie…" : "Zapisz rekord"}
            </Button>
          </form>
        </Card>

        <div className="space-y-6 lg:col-span-3">
          <Card>
            <h2 className="mb-4 text-lg font-bold">Dwubój — najlepsi</h2>
            {athletes.length === 0 ? (
              <EmptyState title="Brak zawodników" subtitle="Dodaj zawodników, aby śledzić ich rekordy." />
            ) : (
              <table className="w-full text-sm">
                <thead>
                  <tr className="text-left text-zinc-500">
                    <th className="py-2 font-semibold">Zawodnik</th>
                    <th className="py-2 font-semibold">Rwanie</th>
                    <th className="py-2 font-semibold">Podrzut</th>
                    <th className="py-2 font-semibold">Dwubój</th>
                  </tr>
                </thead>
                <tbody>
                  {athletes.map((a) => {
                    const best = bestByAthlete.get(a.athlete_id);
                    const total = best?.snatch != null && best?.cleanJerk != null ? best.snatch + best.cleanJerk : null;
                    return (
                      <tr key={a.athlete_id} className="border-t border-[#262c35]">
                        <td className="py-2.5 font-semibold">{a.name}</td>
                        <td className="py-2.5">{best?.snatch != null ? `${best.snatch} kg` : "—"}</td>
                        <td className="py-2.5">{best?.cleanJerk != null ? `${best.cleanJerk} kg` : "—"}</td>
                        <td className="py-2.5 font-bold text-[#d4f542]">{total != null ? `${total} kg` : "—"}</td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </Card>

          <Card>
            <h2 className="mb-4 text-lg font-bold">Ostatnio dodane rekordy</h2>
            {records.length === 0 ? (
              <EmptyState title="Brak rekordów" subtitle={apiRecords === null ? "Brak rekordów lokalnych w tej przeglądarce." : "Żaden zawodnik nie ma jeszcze rekordów w bazie."} />
            ) : (
              <ul className="divide-y divide-[#262c35]">
                {records.slice(0, 20).map((r) => (
                  <li key={r.id} className="flex flex-wrap items-center justify-between gap-2 py-2.5 text-sm">
                    <span>
                      <strong>{r.athlete_name}</strong> — {r.exercise_name}: <strong>{r.load_kg} kg</strong>
                      <span className="text-zinc-500"> · {r.date}</span>
                    </span>
                    {r.verified ? <Badge tone="green">Zweryfikowany</Badge> : <Badge tone="amber">Do weryfikacji</Badge>}
                  </li>
                ))}
              </ul>
            )}
          </Card>
        </div>
      </div>
    </>
  );
}
