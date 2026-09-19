import type { Metadata } from "next";
import "../styles/globals.css";

export const metadata: Metadata = {
  title: "Anti-Slop — Search for signal, not sludge",
  description: "Provenance-aware search ranking by relevance, evidence, originality, and information density.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body className="min-h-screen bg-ink text-paper antialiased">
        <header className="border-b border-white/10">
          <nav className="mx-auto flex max-w-5xl items-center justify-between px-4 py-3" aria-label="Main">
            <a href="/" className="font-mono text-sm tracking-[0.3em]">ANTI-SLOP</a>
            <span className="font-mono text-xs text-white/50">signal, not sludge</span>
          </nav>
        </header>
        <main>{children}</main>
      </body>
    </html>
  );
}
