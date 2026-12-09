// Zawodnicy trenera: lista (GET /coach/athletes) + zakładanie konta
// zawodnika przez trenera (POST /coach/athletes). Zawodnik dostaje
// login/hasło i zmienia hasło przy pierwszym logowaniu w aplikacji Android.
"use client";

import { useCallback, useEffect, useState } from "react";
import { ApiError, createAthlete, listAthletes } from "@/lib/api";
import type { Athlete } from "@/lib/types";
import { Badge, Button, Card, EmptyState, ErrorBox, Field, PageHeader, Spinner, inputCls } from "@/components/ui";

export default function AthletesPage() {
  const [athletes, setAthletes] = useState<Athlete[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [showForm, setShowForm] = useState(false);
  const [saving, setSaving] = useState(false);
  const [form, setForm] = useState({
    name: "",
    email: "",
    password: "",
    birth_date: "",
    bodyweight_kg: "",
    club: "",
  });

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setAthletes(await listAthletes());
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się pobrać zawodników.");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    if (form.password.length < 8) {
      setError("Hasło tymczasowe musi mieć co najmniej 8 znaków — przekaż je zawodnikowi.");
      return;
    }
    setSaving(true);
    try {
      const created = await createAthlete({
        name: form.name.trim(),
        email: form.email.trim(),
        password: form.password,
        birth_date: form.birth_date || null,
        bodyweight_kg: form.bodyweight_kg ? parseFloat(form.bodyweight_kg) : null,
        club: form.club.trim() || null,
      });
      setAthletes((prev) => [...prev, created].sort((a, b) => a.name.localeCompare(b.name, "pl")));
      setForm({ name: "", email: "", password: "", birth_date: "", bodyweight_kg: "", club: "" });
      setShowForm(false);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się utworzyć konta zawodnika.");
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <PageHeader
        title="Zawodnicy"
        subtitle="Konta zawodników zakłada trener. Zawodnik loguje się w aplikacji Android i przy pierwszym logowaniu zmienia hasło."
        actions={<Button onClick={() => setShowForm((v) => !v)}>+ Dodaj zawodnika</Button>}
      />
      <ErrorBox message={error} />

      {showForm && (
        <Card className="mb-6">
          <h2 className="mb-4 text-lg font-bold">Nowe konto zawodnika</h2>
          <form onSubmit={onSubmit} className="grid gap-4 sm:grid-cols-2">
            <Field label="Imię i nazwisko">
              <input className={inputCls} value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} required />
            </Field>
            <Field label="E-mail (login)">
              <input type="email" className={inputCls} value={form.email} onChange={(e) => setForm({ ...form, email: e.target.value })} required />
            </Field>
            <Field label="Hasło tymczasowe" hint="Min. 8 znaków. Zawodnik zmieni je przy pierwszym logowaniu.">
              <input type="text" className={inputCls} value={form.password} onChange={(e) => setForm({ ...form, password: e.target.value })} required />
            </Field>
            <Field label="Data urodzenia">
              <input type="date" className={inputCls} value={form.birth_date} onChange={(e) => setForm({ ...form, birth_date: e.target.value })} />
            </Field>
            <Field label="Masa ciała (kg)">
              <input type="number" step="0.1" min={0} className={inputCls} value={form.bodyweight_kg} onChange={(e) => setForm({ ...form, bodyweight_kg: e.target.value })} />
            </Field>
            <Field label="Klub">
              <input className={inputCls} value={form.club} onChange={(e) => setForm({ ...form, club: e.target.value })} />
            </Field>
            <div className="sm:col-span-2">
              <Button type="submit" disabled={saving}>
                {saving ? "Tworzenie…" : "Utwórz konto zawodnika"}
              </Button>
            </div>
          </form>
        </Card>
      )}

      {loading ? (
        <Spinner />
      ) : athletes.length === 0 ? (
        <EmptyState title="Brak zawodników" subtitle="Dodaj pierwszego zawodnika — wtedy będziesz mógł tworzyć dla niego plany." />
      ) : (
        <ul className="grid gap-4 sm:grid-cols-2">
          {athletes.map((a) => (
            <li key={a.athlete_id}>
              <Card>
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <p className="text-lg font-bold">{a.name}</p>
                    <p className="text-sm text-zinc-400">{a.email}</p>
                  </div>
                  {a.must_change_password && <Badge tone="amber">Do zmiany hasła</Badge>}
                </div>
                <dl className="mt-3 space-y-1 text-sm text-zinc-300">
                  <div className="flex justify-between"><dt className="text-zinc-500">Masa ciała</dt><dd>{a.bodyweight_kg != null ? `${a.bodyweight_kg} kg` : "—"}</dd></div>
                  <div className="flex justify-between"><dt className="text-zinc-500">Data urodzenia</dt><dd>{a.birth_date ?? "—"}</dd></div>
                  <div className="flex justify-between"><dt className="text-zinc-500">Klub</dt><dd>{a.club ?? "—"}</dd></div>
                </dl>
              </Card>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
