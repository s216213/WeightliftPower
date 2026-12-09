// Panel trenera — przegląd dnia: plany na dziś, liczba zawodników,
// przypomnienie o regule widoczności (jutro od 18:00).
"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { ApiError, listAthletes, listPlans } from "@/lib/api";
import type { Athlete, Plan } from "@/lib/types";
import { formatDate, todayWarsaw } from "@/lib/utils";
import { Badge, Button, Card, ErrorBox, PageHeader, Spinner } from "@/components/ui";

export default function CoachDashboard() {
  const today = todayWarsaw();
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [plans, setPlans] = useState<Plan[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    (async () => {
      try {
        const [a, p] = await Promise.all([listAthletes(), listPlans({ date: today })]);
        setAthletes(a);
        setPlans(p);
      } catch (err) {
        setError(err instanceof ApiError ? err.message : "Nie udało się pobrać danych.");
      } finally {
        setLoading(false);
      }
    })();
  }, [today]);

  if (loading) return <Spinner />;

  const published = plans.filter((p) => p.status === "published").length;
  const drafts = plans.length - published;

  return (
    <>
      <PageHeader
        title={`Dzień dobry, trenerze`}
        subtitle={`${formatDate(today)} — dziś masz ${plans.length} planów dla zawodników.`}
        actions={
          <Link href="/plany/nowy">
            <Button>+ Nowy plan</Button>
          </Link>
        }
      />
      <ErrorBox message={error} />

      <div className="mb-6 grid gap-4 sm:grid-cols-3">
        <Card>
          <p className="text-xs font-semibold uppercase tracking-wide text-zinc-400">Zawodnicy</p>
          <p className="mt-2 text-3xl font-black">{athletes.length}</p>
          <Link href="/zawodnicy" className="mt-2 inline-block text-sm font-semibold text-[#d4f542]">
            Zarządzaj zawodnikami →
          </Link>
        </Card>
        <Card>
          <p className="text-xs font-semibold uppercase tracking-wide text-zinc-400">Plany na dziś</p>
          <p className="mt-2 text-3xl font-black">
            {plans.length} <span className="text-base font-semibold text-zinc-400">({published} opublikowanych, {drafts} szkiców)</span>
          </p>
          <Link href="/plany" className="mt-2 inline-block text-sm font-semibold text-[#d4f542]">
            Zobacz plany →
          </Link>
        </Card>
        <Card>
          <p className="text-xs font-semibold uppercase tracking-wide text-zinc-400">Widoczność planu</p>
          <p className="mt-2 text-sm leading-relaxed text-zinc-300">
            Zawodnik widzi plan na dziś oraz — od <strong className="text-zinc-100">18:00</strong> — plan na jutro.
            Opublikuj plan na jutro przed wieczorem, inaczej zawodnik zobaczy „Brak zajęć”.
          </p>
        </Card>
      </div>

      <Card>
        <h2 className="mb-4 text-lg font-bold">Plany na dziś</h2>
        {plans.length === 0 ? (
          <p className="text-sm text-zinc-400">
            Brak planów na dziś. Utwórz pierwszy plan — zawodnicy bez planu widzą w aplikacji „Brak zajęć”.
          </p>
        ) : (
          <ul className="divide-y divide-[#262c35]">
            {plans.map((plan) => {
              const athlete = athletes.find((a) => a.athlete_id === plan.athlete_id);
              return (
                <li key={plan.id} className="flex flex-wrap items-center justify-between gap-3 py-3">
                  <div>
                    <p className="font-semibold">{plan.title}</p>
                    <p className="text-sm text-zinc-400">
                      {athlete?.name ?? "Zawodnik"} · {plan.items.length} ćwiczeń
                    </p>
                  </div>
                  <div className="flex items-center gap-3">
                    <Badge tone={plan.status === "published" ? "green" : "amber"}>
                      {plan.status === "published" ? "Opublikowany" : "Szkic"}
                    </Badge>
                    <Link href={`/plany/${plan.id}`} className="text-sm font-semibold text-[#d4f542]">
                      Edytuj →
                    </Link>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </Card>
    </>
  );
}
