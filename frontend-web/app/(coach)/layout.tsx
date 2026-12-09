// Layout panelu trenera: nawigacja + strażnik roli coach.
// Bez tokenu lub z rolą inną niż coach -> powrót na logowanie.
"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useEffect, useState } from "react";
import { getRole, isLoggedIn, logout } from "@/lib/api";

// Uwaga: (coach) to grupa routingu — nie dodaje segmentu do URL,
// więc podstrony są pod /panel, /plany, /zawodnicy, /obecnosci, /rekordy.
const NAV = [
  { href: "/panel", label: "Panel", exact: true },
  { href: "/plany", label: "Plany treningowe" },
  { href: "/zawodnicy", label: "Zawodnicy" },
  { href: "/obecnosci", label: "Obecności" },
  { href: "/rekordy", label: "Rekordy" },
];

export default function CoachLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const pathname = usePathname();
  const [ready, setReady] = useState(false);

  useEffect(() => {
    if (!isLoggedIn() || getRole() !== "coach") {
      router.replace("/");
      return;
    }
    setReady(true);
  }, [router]);

  if (!ready) return <p className="p-10 text-center text-sm text-zinc-500">Sprawdzanie sesji…</p>;

  return (
    <div className="min-h-screen">
      <header className="sticky top-0 z-10 border-b border-[#262c35] bg-[#0b0d10]/90 backdrop-blur">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-6 gap-y-2 px-4 py-3">
          <Link href="/panel" className="text-lg font-black tracking-tight">
            DWUBÓJ<span className="text-[#d4f542]">.</span>{" "}
            <span className="text-xs font-semibold uppercase tracking-widest text-zinc-500">Trener</span>
          </Link>
          <nav className="flex flex-wrap gap-1">
            {NAV.map((item) => {
              const active = item.exact ? pathname === item.href : pathname.startsWith(item.href);
              return (
                <Link
                  key={item.href}
                  href={item.href}
                  className={`rounded-lg px-3 py-2 text-sm font-semibold transition ${
                    active ? "bg-[#d4f542] text-black" : "text-zinc-300 hover:bg-white/5"
                  }`}
                >
                  {item.label}
                </Link>
              );
            })}
          </nav>
          <button
            onClick={logout}
            className="ml-auto rounded-lg px-3 py-2 text-sm font-semibold text-zinc-400 hover:bg-white/5 hover:text-zinc-100"
          >
            Wyloguj
          </button>
        </div>
      </header>
      <main className="mx-auto max-w-6xl px-4 py-8">{children}</main>
      <footer className="mx-auto max-w-6xl px-4 pb-8 text-xs text-zinc-600">
        Zawodnik widzi plan tylko na dziś + od 18:00 plan na jutro. Brak planu = „Brak zajęć”.
      </footer>
    </div>
  );
}
