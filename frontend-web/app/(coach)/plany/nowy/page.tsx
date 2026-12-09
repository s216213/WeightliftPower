// Nowy plan — edytor (PlanEditor) + POST /coach/plans.
"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import PlanEditor, { type EditorValue } from "@/components/PlanEditor";
import { ApiError, createPlan, listAthletes } from "@/lib/api";
import type { Athlete } from "@/lib/types";
import { ErrorBox, PageHeader, Spinner } from "@/components/ui";

export default function NewPlanPage() {
  const router = useRouter();
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    listAthletes()
      .then(setAthletes)
      .catch((err) => setError(err instanceof ApiError ? err.message : "Nie udało się pobrać zawodników."))
      .finally(() => setLoading(false));
  }, []);

  async function onSubmit(value: EditorValue) {
    setSaving(true);
    setError(null);
    try {
      await createPlan(value);
      router.push("/plany");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zapisać planu.");
    } finally {
      setSaving(false);
    }
  }

  if (loading) return <Spinner />;

  return (
    <>
      <PageHeader title="Nowy plan treningowy" subtitle="Wybierz zawodnika i datę, dodaj ćwiczenia, zapisz jako szkic albo od razu opublikuj." />
      <ErrorBox message={error} />
      {athletes.length === 0 ? (
        <p className="rounded-2xl border border-dashed border-[#262c35] px-6 py-8 text-center text-sm text-zinc-400">
          Najpierw dodaj zawodnika w zakładce „Zawodnicy” — trener zakłada konta zawodników.
        </p>
      ) : (
        <PlanEditor athletes={athletes} saving={saving} onSubmit={onSubmit} />
      )}
    </>
  );
}
