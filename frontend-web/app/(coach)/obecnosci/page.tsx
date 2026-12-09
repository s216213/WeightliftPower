// Obecności na dziś: lista zawodników + plan na dziś (jeśli jest),
// oznaczanie present / absent / late / excused (POST /coach/attendance,
// upsert na dzień). Stan oznaczeń pochodzi z backendu
// (GET /coach/attendance?date=); tylko gdy backend nie odpowiada,
// strona startuje z pustymi oznaczeniami.
"use client";

import { useCallback, useEffect, useState } from "react";
import { ATTENDANCE_LABELS, ATTENDANCE_ORDER, ApiError, listAthletes, listAttendance, listPlans, markAttendance } from "@/lib/api";
import type { Athlete, AttendanceStatus, Plan } from "@/lib/types";
import { formatDate, todayWarsaw } from "@/lib/utils";
import { Badge, Button, EmptyState, ErrorBox, PageHeader, Spinner } from "@/components/ui";

export default function AttendancePage() {
  const [date, setDate] = useState(todayWarsaw());
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [plans, setPlans] = useState<Plan[]>([]);
  const [marked, setMarked] = useState<Record<string, AttendanceStatus>>({});
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busyId, setBusyId] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [a, p] = await Promise.all([listAthletes(), listPlans({ date })]);
      setAthletes(a);
      setPlans(p);
      // Oznaczenia z backendu; awaria tego endpointu nie blokuje strony.
      try {
        const att = await listAttendance({ date });
        const next: Record<string, AttendanceStatus> = {};
        for (const row of att) next[row.athlete_id] = row.status;
        setMarked(next);
      } catch {
        setMarked({});
      }
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się pobrać danych.");
    } finally {
      setLoading(false);
    }
  }, [date]);

  useEffect(() => {
    load();
  }, [load]);

  async function mark(athlete: Athlete, status: AttendanceStatus) {
    const plan = plans.find((p) => p.athlete_id === athlete.athlete_id);
    setBusyId(athlete.athlete_id);
    setError(null);
    try {
      await markAttendance({
        athlete_id: athlete.athlete_id,
        plan_id: plan?.id ?? null,
        date,
        status,
      });
      setMarked((prev) => ({ ...prev, [athlete.athlete_id]: status }));
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się oznaczyć obecności.");
    } finally {
      setBusyId(null);
    }
  }

  const counts = Object.values(marked).reduce<Record<string, number>>((acc, s) => {
    acc[s] = (acc[s] ?? 0) + 1;
    return acc;
  }, {});

  return (
    <>
      <PageHeader
        title="Obecności"
        subtitle={`${formatDate(date)} — oznacz, kto był na treningu. Bez planu na dziś zawodnik widzi „Brak zajęć”.`}
        actions={
          <input type="date" value={date} onChange={(e) => setDate(e.target.value)} className="rounded-xl border border-[#262c35] bg-[#12151a] px-3.5 py-2.5 text-sm" />
        }
      />
      <ErrorBox message={error} />

      <div className="mb-6 flex flex-wrap gap-2">
        {(Object.keys(ATTENDANCE_LABELS) as AttendanceStatus[]).map((s) => (
          <Badge key={s} tone={s === "present" ? "green" : s === "absent" ? "red" : s === "late" ? "amber" : "blue"}>
            {ATTENDANCE_LABELS[s]}: {counts[s] ?? 0}
          </Badge>
        ))}
        <span className="text-sm text-zinc-500">Nieoznaczonych: {athletes.length - Object.keys(marked).length}</span>
      </div>

      {loading ? (
        <Spinner />
      ) : athletes.length === 0 ? (
        <EmptyState title="Brak zawodników" subtitle="Dodaj zawodników, aby oznaczać ich obecność." />
      ) : (
        <ul className="space-y-3">
          {athletes.map((a) => {
            const plan = plans.find((p) => p.athlete_id === a.athlete_id);
            const status = marked[a.athlete_id];
            return (
              <li key={a.athlete_id} className="rounded-2xl border border-[#262c35] bg-[#12151a] p-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div>
                    <p className="font-bold">{a.name}</p>
                    <p className="text-sm text-zinc-400">
                      {plan ? `Plan: ${plan.title} (${plan.items.length} ćwiczeń)` : "Brak planu na ten dzień"}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-2">
                    {ATTENDANCE_ORDER.map((s) => (
                      <Button
                        key={s}
                        variant={status === s ? "primary" : "outline"}
                        disabled={busyId === a.athlete_id}
                        onClick={() => mark(a, s)}
                      >
                        {ATTENDANCE_LABELS[s]}
                      </Button>
                    ))}
                  </div>
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </>
  );
}
