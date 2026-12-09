// Edytor planów trenera: ćwiczenia z bazy, serie x powtórzenia x kg / %1RM,
// przerwa, notatki, kolejność (przeciąganie + strzałki), szablony,
// zapis jako szkic lub publikacja. Publikacja = zawodnik widzi plan
// wg reguły: dziś zawsze, jutro od 18:00.
"use client";

import { useEffect, useMemo, useState } from "react";
import type { Athlete, Exercise, Plan, PlanItemInput, PlanStatus } from "@/lib/types";
import { CATEGORY_LABELS, EXERCISES, exerciseByName, exerciseBySlug, exerciseUuid, exerciseUuidFromApi } from "@/lib/exercises";
import { listExercises } from "@/lib/api";
import { Button, ErrorBox, Field, inputCls } from "@/components/ui";
import { addDays } from "@/lib/utils";

/** Jedna pozycja katalogu ćwiczeń: z backendu (id) albo statyczna (id=null). */
interface CatalogEntry {
  slug: string;
  name: string;
  category: Exercise["category"];
  description: string;
  /** UUID z GET /coach/exercises; null = fallback statyczny bez UUID. */
  id: string | null;
}

export interface EditorItem {
  key: string;
  slug: string;
  /** UUID z serwera (przy edycji istniejącego planu) — ma pierwszeństwo. */
  exerciseId?: string;
  sets: string;
  reps: string;
  loadMode: "kg" | "pct";
  loadKg: string;
  loadPct: string;
  restS: string;
  notes: string;
}

export interface EditorValue {
  athlete_id: string;
  date: string;
  title: string;
  notes: string;
  status: PlanStatus;
  items: PlanItemInput[];
}

let keyCounter = 0;
function nextKey(): string {
  keyCounter += 1;
  return `item-${Date.now()}-${keyCounter}`;
}

function planToItems(plan: Plan): EditorItem[] {
  return plan.items.map((it) => {
    const slug = exerciseByName(it.exercise_name ?? "")?.slug ?? "";
    return {
      key: nextKey(),
      slug,
      exerciseId: it.exercise_id,
      sets: it.sets != null ? String(it.sets) : "3",
      reps: it.reps != null ? String(it.reps) : "3",
      loadMode: it.load_pct_1rm != null ? "pct" : "kg",
      loadKg: it.load_kg != null ? String(it.load_kg) : "",
      loadPct: it.load_pct_1rm != null ? String(it.load_pct_1rm) : "",
      restS: it.rest_s != null ? String(it.rest_s) : "120",
      notes: it.notes ?? "",
    };
  });
}

const TEMPLATES: { name: string; items: Array<Partial<EditorItem> & { slug: string }> }[] = [
  {
    name: "Rwanie ciężkie",
    items: [
      { slug: "rwanie", sets: "5", reps: "2", loadMode: "pct", loadPct: "80", restS: "180" },
      { slug: "rwanie-z-zawieszenia", sets: "4", reps: "2", loadMode: "pct", loadPct: "75", restS: "150" },
      { slug: "przysiad-przedni", sets: "5", reps: "3", loadMode: "pct", loadPct: "80", restS: "180" },
    ],
  },
  {
    name: "Podrzut + przysiad",
    items: [
      { slug: "podrzut", sets: "5", reps: "2", loadMode: "pct", loadPct: "80", restS: "180" },
      { slug: "zarzut", sets: "4", reps: "2", loadMode: "pct", loadPct: "85", restS: "150" },
      { slug: "przysiad-tyl", sets: "5", reps: "3", loadMode: "pct", loadPct: "82", restS: "180" },
    ],
  },
  {
    name: "Siła: ciąg + akcesoria",
    items: [
      { slug: "martwy-ciag", sets: "5", reps: "3", loadMode: "pct", loadPct: "85", restS: "180" },
      { slug: "wioslowanie", sets: "4", reps: "8", loadMode: "kg", loadKg: "60", restS: "120" },
      { slug: "wyciskanie-zolnierskie", sets: "4", reps: "6", loadMode: "kg", loadKg: "40", restS: "120" },
    ],
  },
];

export default function PlanEditor({
  athletes,
  initialPlan = null,
  saving,
  onSubmit,
}: {
  athletes: Athlete[];
  initialPlan?: Plan | null;
  saving: boolean;
  onSubmit: (value: EditorValue) => Promise<void>;
}) {
  const [athleteId, setAthleteId] = useState(initialPlan?.athlete_id ?? athletes[0]?.athlete_id ?? "");
  const [date, setDate] = useState(initialPlan?.date ?? new Date().toISOString().slice(0, 10));
  const [title, setTitle] = useState(initialPlan?.title ?? "");
  const [notes, setNotes] = useState(initialPlan?.notes ?? "");
  const [items, setItems] = useState<EditorItem[]>(initialPlan ? planToItems(initialPlan) : []);
  const [addSlug, setAddSlug] = useState(EXERCISES[0].slug);
  const [error, setError] = useState<string | null>(null);
  const [dragKey, setDragKey] = useState<string | null>(null);
  // Ćwiczenia z backendu (GET /coach/exercises) — źródło UUID.
  // null = backend nie odpowiedział, używamy statycznej listy EXERCISES.
  const [apiExercises, setApiExercises] = useState<Exercise[] | null>(null);

  useEffect(() => {
    let alive = true;
    listExercises()
      .then((ex) => {
        if (alive) setApiExercises(ex);
      })
      .catch(() => {
        if (alive) setApiExercises(null);
      });
    return () => {
      alive = false;
    };
  }, []);

  /** Katalog do dropdownów: z API (z UUID) albo statyczny fallback. */
  const catalog: CatalogEntry[] = useMemo(() => {
    if (apiExercises) {
      return apiExercises.map((e) => {
        const def = exerciseByName(e.name);
        return {
          slug: def?.slug ?? `api:${e.id}`,
          name: e.name,
          category: e.category,
          description: def?.description ?? "",
          id: e.id,
        };
      });
    }
    return EXERCISES.map((e) => ({ ...e, id: null as string | null }));
  }, [apiExercises]);

  const catalogBySlug = (slug: string): CatalogEntry | undefined =>
    catalog.find((c) => c.slug === slug);

  // Po załadowaniu listy z API wybrany slug mógł zniknąć z katalogu.
  useEffect(() => {
    if (apiExercises && !catalogBySlug(addSlug) && catalog[0]) setAddSlug(catalog[0].slug);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [apiExercises]);

  const athlete = useMemo(() => athletes.find((a) => a.athlete_id === athleteId), [athletes, athleteId]);

  function updateItem(key: string, patch: Partial<EditorItem>) {
    setItems((prev) => prev.map((it) => (it.key === key ? { ...it, ...patch } : it)));
  }

  function moveItem(key: string, dir: -1 | 1) {
    setItems((prev) => {
      const idx = prev.findIndex((it) => it.key === key);
      const target = idx + dir;
      if (idx < 0 || target < 0 || target >= prev.length) return prev;
      const copy = [...prev];
      [copy[idx], copy[target]] = [copy[target], copy[idx]];
      return copy;
    });
  }

  function addExercise(slug?: string) {
    const s = slug ?? addSlug;
    const entry = catalogBySlug(s);
    setItems((prev) => [
      ...prev,
      { key: nextKey(), slug: s, exerciseId: entry?.id ?? undefined, sets: "3", reps: "3", loadMode: "pct", loadKg: "", loadPct: "80", restS: "120", notes: "" },
    ]);
  }

  function applyTemplate(name: string) {
    const tpl = TEMPLATES.find((t) => t.name === name);
    if (!tpl) return;
    setItems((prev) => [
      ...prev,
      ...tpl.items.map((t) => ({
        key: nextKey(),
        slug: t.slug,
        sets: t.sets ?? "3",
        reps: t.reps ?? "3",
        loadMode: t.loadMode ?? ("pct" as const),
        loadKg: t.loadKg ?? "",
        loadPct: t.loadPct ?? "",
        restS: t.restS ?? "120",
        notes: "",
      })),
    ]);
  }

  function buildItems(): PlanItemInput[] | null {
    const missing: string[] = [];
    const out: PlanItemInput[] = [];
    for (const it of items) {
      // UUID z planu (edycja) albo z katalogu pobranego z backendu
      // (GET /coach/exercises); statyczna mapa to ostateczność.
      const exerciseId =
        it.exerciseId ??
        catalogBySlug(it.slug)?.id ??
        exerciseUuidFromApi(it.slug, apiExercises) ??
        exerciseUuid(it.slug);
      if (!exerciseId) {
        missing.push(catalogBySlug(it.slug)?.name ?? exerciseBySlug(it.slug)?.name ?? it.slug);
        continue;
      }
      const sets = parseInt(it.sets, 10);
      const reps = parseInt(it.reps, 10);
      if (Number.isNaN(sets) || Number.isNaN(reps) || sets < 1 || reps < 1) {
        setError(`Nieprawidłowe serie/powtórzenia przy ćwiczeniu „${catalogBySlug(it.slug)?.name ?? exerciseBySlug(it.slug)?.name ?? it.slug}”.`);
        return null;
      }
      out.push({
        exercise_id: exerciseId,
        sets,
        reps,
        load_kg: it.loadMode === "kg" && it.loadKg !== "" ? parseFloat(it.loadKg) : null,
        load_pct_1rm: it.loadMode === "pct" && it.loadPct !== "" ? parseFloat(it.loadPct) : null,
        rest_s: it.restS !== "" ? parseInt(it.restS, 10) : null,
        notes: it.notes.trim() || null,
      });
    }
    if (missing.length > 0) {
      setError(
        `Nie można zapisać: backend (GET /coach/exercises) nie zwrócił UUID dla ćwiczeń: ${missing.join(", ")}. ` +
          `Sprawdź, czy API działa i czy ćwiczenia są w bazie (seed migracji 0003).`,
      );
      return null;
    }
    return out;
  }

  async function submit(status: PlanStatus) {
    setError(null);
    if (!athleteId) return setError("Wybierz zawodnika.");
    if (!title.trim()) return setError("Podaj tytuł planu.");
    if (items.length === 0) return setError("Dodaj co najmniej jedno ćwiczenie.");
    const built = buildItems();
    if (!built) return;
    await onSubmit({ athlete_id: athleteId, date, title: title.trim(), notes: notes.trim() || "", status, items: built });
  }

  return (
    <div className="space-y-6">
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Field label="Zawodnik">
          <select className={inputCls} value={athleteId} onChange={(e) => setAthleteId(e.target.value)}>
            {athletes.map((a) => (
              <option key={a.athlete_id} value={a.athlete_id}>
                {a.name} ({a.email})
              </option>
            ))}
          </select>
        </Field>
        <Field label="Data treningu">
          <input type="date" className={inputCls} value={date} onChange={(e) => setDate(e.target.value)} />
        </Field>
        <Field label="Tytuł planu">
          <input
            className={inputCls}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="np. Rwanie ciężkie"
          />
        </Field>
        <Field label="Szablon">
          <select
            className={inputCls}
            defaultValue=""
            onChange={(e) => {
              if (e.target.value) applyTemplate(e.target.value);
              e.target.value = "";
            }}
          >
            <option value="">— wstaw szablon —</option>
            {TEMPLATES.map((t) => (
              <option key={t.name} value={t.name}>
                {t.name}
              </option>
            ))}
          </select>
        </Field>
      </div>

      <Field label="Notatki trenera (widzi je zawodnik)">
        <textarea className={inputCls} rows={2} value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="np. Skup się na pracy nóg w rwaniu." />
      </Field>

      {/* Dodawanie ćwiczenia */}
      <div className="flex flex-wrap items-end gap-3 rounded-2xl border border-[#262c35] bg-[#12151a] p-4">
        <div className="min-w-64 flex-1">
          <Field label="Dodaj ćwiczenie">
            <select className={inputCls} value={addSlug} onChange={(e) => setAddSlug(e.target.value)}>
              {(Object.keys(CATEGORY_LABELS) as Array<keyof typeof CATEGORY_LABELS>).map((cat) => (
                <optgroup key={cat} label={CATEGORY_LABELS[cat]}>
                  {catalog.filter((e) => e.category === cat).map((e) => (
                    <option key={e.slug} value={e.slug}>
                      {e.name}
                    </option>
                  ))}
                </optgroup>
              ))}
            </select>
          </Field>
        </div>
        <Button variant="outline" onClick={() => addExercise()}>
          + Dodaj do planu
        </Button>
        <p className="w-full text-xs text-zinc-500">
          Kolejność zmienisz, przeciągając wiersz za uchwyt albo strzałkami ↑ ↓. Zawodnik w aplikacji
          {athlete ? ` (${athlete.name})` : ""} zobaczy plan {date === new Date().toISOString().slice(0, 10) ? "dziś" : `dnia ${date}`} po publikacji.
          {apiExercises === null && " Lista ćwiczeń jest lokalna — backend (GET /coach/exercises) nie odpowiada, więc zapis planu może się nie udać."}
        </p>
      </div>

      {/* Lista ćwiczeń */}
      {items.length === 0 ? (
        <p className="rounded-2xl border border-dashed border-[#262c35] px-6 py-8 text-center text-sm text-zinc-400">
          Plan jest pusty — dodaj pierwsze ćwiczenie z listy powyżej albo wstaw szablon.
        </p>
      ) : (
        <ol className="space-y-3">
          {items.map((it, idx) => {
            const def = catalogBySlug(it.slug) ?? exerciseBySlug(it.slug);
            return (
              <li
                key={it.key}
                draggable
                onDragStart={() => setDragKey(it.key)}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  if (!dragKey || dragKey === it.key) return;
                  setItems((prev) => {
                    const from = prev.findIndex((x) => x.key === dragKey);
                    const to = prev.findIndex((x) => x.key === it.key);
                    if (from < 0 || to < 0) return prev;
                    const copy = [...prev];
                    const [moved] = copy.splice(from, 1);
                    copy.splice(to, 0, moved);
                    return copy;
                  });
                  setDragKey(null);
                }}
                className="rounded-2xl border border-[#262c35] bg-[#12151a] p-4"
              >
                <div className="flex items-start gap-3">
                  <span className="cursor-grab select-none rounded-lg bg-white/5 px-2 py-1 text-xs font-bold text-zinc-400" title="Przeciągnij, aby zmienić kolejność">
                    {idx + 1}. ⠿
                  </span>
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <select
                        className="min-w-52 rounded-xl border border-[#262c35] bg-[#0b0d10] px-3 py-2 text-sm font-semibold outline-none"
                        value={it.slug}
                        onChange={(e) => updateItem(it.key, { slug: e.target.value, exerciseId: undefined })}
                      >
                        {(Object.keys(CATEGORY_LABELS) as Array<keyof typeof CATEGORY_LABELS>).map((cat) => (
                          <optgroup key={cat} label={CATEGORY_LABELS[cat]}>
                            {catalog.filter((e) => e.category === cat).map((e) => (
                              <option key={e.slug} value={e.slug}>
                                {e.name}
                              </option>
                            ))}
                          </optgroup>
                        ))}
                      </select>
                      <span className="text-xs text-zinc-500">{def?.description ?? ""}</span>
                    </div>
                    <div className="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                      <Field label="Serie">
                        <input type="number" min={1} className={inputCls} value={it.sets} onChange={(e) => updateItem(it.key, { sets: e.target.value })} />
                      </Field>
                      <Field label="Powtórzenia">
                        <input type="number" min={1} className={inputCls} value={it.reps} onChange={(e) => updateItem(it.key, { reps: e.target.value })} />
                      </Field>
                      <Field label="Obciążenie">
                        <select className={inputCls} value={it.loadMode} onChange={(e) => updateItem(it.key, { loadMode: e.target.value as "kg" | "pct" })}>
                          <option value="pct">% 1RM</option>
                          <option value="kg">kg</option>
                        </select>
                      </Field>
                      <Field label={it.loadMode === "kg" ? "Kilogramy" : "% 1RM"}>
                        <input
                          type="number"
                          step="0.5"
                          min={0}
                          className={inputCls}
                          value={it.loadMode === "kg" ? it.loadKg : it.loadPct}
                          onChange={(e) =>
                            updateItem(it.key, it.loadMode === "kg" ? { loadKg: e.target.value } : { loadPct: e.target.value })
                          }
                          placeholder={it.loadMode === "kg" ? "np. 100" : "np. 80"}
                        />
                      </Field>
                      <Field label="Przerwa (s)">
                        <input type="number" min={0} step={15} className={inputCls} value={it.restS} onChange={(e) => updateItem(it.key, { restS: e.target.value })} />
                      </Field>
                      <Field label="Notatka">
                        <input className={inputCls} value={it.notes} onChange={(e) => updateItem(it.key, { notes: e.target.value })} placeholder="np. tempo 3-1" />
                      </Field>
                    </div>
                  </div>
                  <div className="flex flex-col gap-1">
                    <button onClick={() => moveItem(it.key, -1)} disabled={idx === 0} className="rounded-lg bg-white/5 px-2 py-1 text-sm disabled:opacity-30" title="W górę">↑</button>
                    <button onClick={() => moveItem(it.key, 1)} disabled={idx === items.length - 1} className="rounded-lg bg-white/5 px-2 py-1 text-sm disabled:opacity-30" title="W dół">↓</button>
                    <button
                      onClick={() => setItems((prev) => prev.filter((x) => x.key !== it.key))}
                      className="rounded-lg bg-red-500/15 px-2 py-1 text-sm text-red-300"
                      title="Usuń ćwiczenie"
                    >
                      ✕
                    </button>
                  </div>
                </div>
              </li>
            );
          })}
        </ol>
      )}

      <ErrorBox message={error} />

      <div className="flex flex-wrap gap-3">
        <Button disabled={saving} onClick={() => submit("published")}>
          {saving ? "Zapisywanie…" : "✓ Opublikuj plan"}
        </Button>
        <Button variant="outline" disabled={saving} onClick={() => submit("draft")}>
          Zapisz jako szkic
        </Button>
        <Button variant="ghost" disabled={saving} onClick={() => setDate(addDays(date, 1))}>
          Przesuń plan na jutro →
        </Button>
      </div>
      <p className="text-xs text-zinc-500">
        Opublikowany plan zawodnik zobaczy dziś, a plan na jutro — od 18:00 dnia poprzedniego. Szkic jest widoczny tylko dla Ciebie.
      </p>
    </div>
  );
}
