// Lista planów trenera: pasek 7 dni (kalendarz), filtr zawodnika,
// kopiowanie dnia na jutro, publikacja / cofnięcie do szkicu.
"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { ApiError, createPlan, listAthletes, listPlans, publishPlan, unpublishPlan } from "@/lib/api";
import type { Athlete, Plan } from "@/lib/types";
import { addDays, formatDate, formatDateShort, formatLoad, formatSetsReps, todayWarsaw, weekdayShort } from "@/lib/utils";
import { Badge, Button, EmptyState, ErrorBox, PageHeader, Spinner } from "@/components/ui";

export default function PlansPage() {
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [plans, setPlans] = useState<Plan[]>([]);
  const [athleteId, setAthleteId] = useState("");
  const [date, setDate] = useState(todayWarsaw());
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busyId, setBusyId] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [a, p] = await Promise.all([
        listAthletes(),
        listPlans({ athlete_id: athleteId || undefined, date }),
      ]);
      setAthletes(a);
      setPlans(p);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się pobrać planów.");
    } finally {
      setLoading(false);
    }
  }, [athleteId, date]);

  useEffect(() => {
    load();
  }, [load]);

  async function copyToTomorrow(plan: Plan) {
    setBusyId(plan.id);
    setError(null);
    try {
      await createPlan({
        athlete_id: plan.athlete_id,
        date: addDays(plan.date, 1),
        title: plan.title,
        notes: plan.notes,
        status: "draft",
        items: plan.items.map((it) => ({
          exercise_id: it.exercise_id,
          sets: it.sets,
          reps: it.reps,
          load_kg: it.load_kg,
          load_pct_1rm: it.load_pct_1rm,
          rest_s: it.rest_s,
          notes: it.notes,
        })),
      });
      setDate(addDays(plan.date, 1));
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się skopiować planu.");
    } finally {
      setBusyId(null);
    }
  }

  async function togglePublish(plan: Plan) {
    setBusyId(plan.id);
    try {
      const updated = plan.status === "published" ? await unpublishPlan(plan.id) : await publishPlan(plan.id);
      setPlans((prev) => prev.map((p) => (p.id === plan.id ? updated : p)));
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zmienić statusu planu.");
    } finally {
      setBusyId(null);
    }
  }

  const weekDays = Array.from({ length: 7 }, (_, i) => addDays(todayWarsaw(), i - 3));

  return (
    <>
      <PageHeader
        title="Plany treningowe"
        subtitle="Trener widzi wszystkie plany bez limitu — zawodnik zobaczy je dopiero wg reguły widoczności."
        actions={
          <Link href="/plany/nowy">
            <Button>+ Nowy plan</Button>
          </Link>
        }
      />

      {/* Pasek 7 dni */}
      <div className="mb-4 flex gap-2 overflow-x-auto pb-1">
        {weekDays.map((d) => (
          <button
            key={d}
            onClick={() => setDate(d)}
            className={`min-w-20 rounded-xl border px-3 py-2 text-center transition ${
              d === date ? "border-[#d4f542] bg-[#d4f542] text-black" : "border-[#262c35] bg-[#12151a] text-zinc-300 hover:bg-white/5"
            }`}
          >
            <span className="block text-xs font-semibold uppercase">{weekdayShort(d)}</span>
            <span className="block text-sm font-bold">{formatDateShort(d)}</span>
            {d === todayWarsaw() && <span className="block text-[10px] font-semibold">DZIŚ</span>}
          </button>
        ))}
        <input
          type="date"
          value={date}
          onChange={(e) => setDate(e.target.value)}
          className="rounded-xl border border-[#262c35] bg-[#12151a] px-3 py-2 text-sm"
          aria-label="Wybierz datę"
        />
      </div>

      <div className="mb-6 flex flex-wrap items-center gap-3">
        <select
          value={athleteId}
          onChange={(e) => setAthleteId(e.target.value)}
          className="rounded-xl border border-[#262c35] bg-[#12151a] px-3.5 py-2.5 text-sm"
        >
          <option value="">Wszyscy zawodnicy</option>
          {athletes.map((a) => (
            <option key={a.athlete_id} value={a.athlete_id}>
              {a.name}
            </option>
          ))}
        </select>
        <span className="text-sm text-zinc-400">{formatDate(date)}</span>
      </div>

      <ErrorBox message={error} />
      {loading ? (
        <Spinner />
      ) : plans.length === 0 ? (
        <EmptyState
          title="Brak planów na ten dzień"
          subtitle="Zawodnicy bez planu zobaczą w aplikacji „Brak zajęć”. Utwórz plan albo skopiuj plan z innego dnia."
        />
      ) : (
        <ul className="space-y-4">
          {plans.map((plan) => {
            const athlete = athletes.find((a) => a.athlete_id === plan.athlete_id);
            return (
              <li key={plan.id} className="rounded-2xl border border-[#262c35] bg-[#12151a] p-5">
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <h2 className="text-lg font-bold">{plan.title}</h2>
                      <Badge tone={plan.status === "published" ? "green" : "amber"}>
                        {plan.status === "published" ? "Opublikowany" : "Szkic"}
                      </Badge>
                    </div>
                    <p className="mt-1 text-sm text-zinc-400">
                      {athlete?.name ?? "Zawodnik"} · {formatDate(plan.date)}
                      {plan.notes ? ` · ${plan.notes}` : ""}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-2">
                    <Link href={`/plany/${plan.id}`}>
                      <Button variant="outline">Edytuj</Button>
                    </Link>
                    <Button variant="ghost" disabled={busyId === plan.id} onClick={() => copyToTomorrow(plan)}>
                      Kopiuj na jutro
                    </Button>
                    <Button variant="ghost" disabled={busyId === plan.id} onClick={() => togglePublish(plan)}>
                      {plan.status === "published" ? "Cofnij do szkicu" : "Opublikuj"}
                    </Button>
                  </div>
                </div>
                <ol className="mt-4 space-y-1.5">
                  {plan.items.map((it, i) => (
                    <li key={it.id} className="flex flex-wrap gap-x-3 text-sm">
                      <span className="w-6 font-bold text-zinc-500">{i + 1}.</span>
                      <span className="font-semibold">{it.exercise_name ?? "Ćwiczenie"}</span>
                      <span className="text-zinc-400">
                        {formatSetsReps(it)} · {formatLoad(it)}
                        {it.rest_s != null ? ` · przerwa ${it.rest_s} s` : ""}
                        {it.notes ? ` · ${it.notes}` : ""}
                      </span>
                    </li>
                  ))}
                </ol>
              </li>
            );
          })}
        </ul>
      )}
    </>
  );
}
