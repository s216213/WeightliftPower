import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Dwubój — Panel Trenera",
  description:
    "Panel trenera platformy dwuboju olimpijskiego: plany treningowe, obecności, zawodnicy i rekordy życiowe.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="pl">
      <body className="min-h-screen bg-[#0b0d10] text-zinc-100 antialiased">{children}</body>
    </html>
  );
}
