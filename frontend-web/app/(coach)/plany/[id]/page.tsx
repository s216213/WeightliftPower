// Edycja planu — GET /coach/plans/:id + PUT /coach/plans/:id.
"use client";

import { use, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import PlanEditor, { type EditorValue } from "@/components/PlanEditor";
import { ApiError, getPlanById, listAthletes, updatePlan } from "@/lib/api";
import type { Athlete, Plan } from "@/lib/types";
import { ErrorBox, PageHeader, Spinner } from "@/components/ui";

export default function EditPlanPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  const router = useRouter();
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [plan, setPlan] = useState<Plan | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    (async () => {
      try {
        const [a, p] = await Promise.all([listAthletes(), getPlanById(id)]);
        setAthletes(a);
        if (!p) setError("Nie znaleziono planu.");
        setPlan(p);
      } catch (err) {
        setError(err instanceof ApiError ? err.message : "Nie udało się pobrać planu.");
      } finally {
        setLoading(false);
      }
    })();
  }, [id]);

  async function onSubmit(value: EditorValue) {
    setSaving(true);
    setError(null);
    try {
      // Zmiana zawodnika/daty po utworzeniu nie jest wspierana przez
      // backend (PUT przyjmuje tytuł, notatki, status i pozycje) —
      // edytujemy więc tytuł, notatki, status i ćwiczenia.
      await updatePlan(id, {
        title: value.title,
        notes: value.notes,
        status: value.status,
        items: value.items,
      });
      router.push("/plany");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zapisać zmian.");
    } finally {
      setSaving(false);
    }
  }

  if (loading) return <Spinner />;
  if (!plan) return <ErrorBox message={error ?? "Nie znaleziono planu."} />;

  return (
    <>
      <PageHeader
        title={`Edycja planu: ${plan.title}`}
        subtitle="Zmiana zawodnika lub daty wymaga utworzenia nowego planu (backend nie wspiera tego w PUT)."
      />
      <ErrorBox message={error} />
      <PlanEditor athletes={athletes} initialPlan={plan} saving={saving} onSubmit={onSubmit} />
    </>
  );
}
