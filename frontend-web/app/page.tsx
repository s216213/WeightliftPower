// Logowanie trenera. Zawodnik NIE ma wersji web — loguje się tylko
// w aplikacji Android; gdyby zawodnik spróbował tu wejść, blokujemy go
// czytelnym komunikatem (backend i tak odrzuci jego rolę na /coach/*).
"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { ApiError, changePassword, getRole, isLoggedIn, login } from "@/lib/api";
import { Button, ErrorBox, Field, inputCls } from "@/components/ui";

export default function LoginPage() {
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [mustChange, setMustChange] = useState(false);
  const [newPassword, setNewPassword] = useState("");
  const [newPassword2, setNewPassword2] = useState("");

  useEffect(() => {
    // Grupa (coach) nie dodaje segmentu do URL: panel trenera jest pod /panel.
    if (isLoggedIn() && getRole() === "coach") router.replace("/panel");
  }, [router]);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      const tokens = await login(email.trim(), password);
      if (tokens.role !== "coach") {
        setError(
          "To konto należy do zawodnika. Zawodnicy korzystają wyłącznie z aplikacji Android — panel web jest tylko dla trenera.",
        );
        return;
      }
      if (tokens.must_change_password) {
        setMustChange(true);
        return;
      }
      router.replace("/panel");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zalogować. Sprawdź dane i połączenie z backendem.");
    } finally {
      setBusy(false);
    }
  }

  async function onChangePassword(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    if (newPassword.length < 8) {
      setError("Nowe hasło musi mieć co najmniej 8 znaków.");
      return;
    }
    if (newPassword !== newPassword2) {
      setError("Nowe hasła nie są identyczne.");
      return;
    }
    setBusy(true);
    try {
      await changePassword(password, newPassword);
      router.replace("/panel");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Nie udało się zmienić hasła.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="flex min-h-screen items-center justify-center px-4 py-10">
      <div className="w-full max-w-md">
        <div className="mb-8 text-center">
          <p className="text-4xl font-black tracking-tight">
            DWUBÓJ<span className="text-[#d4f542]">.</span>
          </p>
          <p className="mt-2 text-sm text-zinc-400">Panel trenera — rwanie · podrzut · dwubój olimpijski</p>
        </div>

        <div className="rounded-2xl border border-[#262c35] bg-[#12151a] p-6 sm:p-8">
          {mustChange ? (
            <>
              <h1 className="text-xl font-bold">Ustaw nowe hasło</h1>
              <p className="mt-1 text-sm text-zinc-400">
                To pierwsze logowanie — zmień hasło tymczasowe nadane przez administratora.
              </p>
              <form onSubmit={onChangePassword} className="mt-6 space-y-4">
                <Field label="Nowe hasło">
                  <input type="password" className={inputCls} value={newPassword} onChange={(e) => setNewPassword(e.target.value)} autoComplete="new-password" />
                </Field>
                <Field label="Powtórz nowe hasło">
                  <input type="password" className={inputCls} value={newPassword2} onChange={(e) => setNewPassword2(e.target.value)} autoComplete="new-password" />
                </Field>
                <ErrorBox message={error} />
                <Button type="submit" disabled={busy} className="w-full">
                  {busy ? "Zapisywanie…" : "Zmień hasło i wejdź"}
                </Button>
              </form>
            </>
          ) : (
            <>
              <h1 className="text-xl font-bold">Zaloguj się jako trener</h1>
              <p className="mt-1 text-sm text-zinc-400">Tylko konto trenera ma dostęp do panelu web.</p>
              <form onSubmit={onSubmit} className="mt-6 space-y-4">
                <Field label="E-mail">
                  <input
                    type="email"
                    className={inputCls}
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    placeholder="trener@klub.pl"
                    autoComplete="email"
                    required
                  />
                </Field>
                <Field label="Hasło">
                  <input
                    type="password"
                    className={inputCls}
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    autoComplete="current-password"
                    required
                  />
                </Field>
                <ErrorBox message={error} />
                <Button type="submit" disabled={busy} className="w-full">
                  {busy ? "Logowanie…" : "Zaloguj się"}
                </Button>
              </form>
            </>
          )}
        </div>

        <p className="mt-4 text-center text-xs leading-relaxed text-zinc-500">
          Zawodnik? Otwórz aplikację Android — plan na dziś zobaczysz tam, a plan na jutro od 18:00.
          Brak planu oznacza „Brak zajęć”.
        </p>
      </div>
    </main>
  );
}
