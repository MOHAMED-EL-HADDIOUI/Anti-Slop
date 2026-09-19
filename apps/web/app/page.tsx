"use client";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { motion } from "framer-motion";

const STAGES = [
  "Scanning signal...",
  "Checking provenance...",
  "Measuring density...",
  "Comparing sources...",
  "Ranking evidence...",
];

export default function Home() {
  const [q, setQ] = useState("");
  const router = useRouter();
  return (
    <div className="mx-auto flex min-h-[80vh] max-w-3xl flex-col items-center justify-center px-4 text-center">
      <motion.h1
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        className="font-mono text-4xl tracking-[0.25em] md:text-6xl"
      >
        ANTI-SLOP
      </motion.h1>
      <p className="mt-3 text-lg text-white/70">Search for signal, not sludge.</p>
      <form
        className="mt-8 w-full"
        onSubmit={(e) => {
          e.preventDefault();
          if (q.trim()) router.push(`/search?q=${encodeURIComponent(q)}`);
        }}
      >
        <label htmlFor="q" className="sr-only">Search the web</label>
        <input
          id="q"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Search the web..."
          className="w-full rounded-xl border border-white/15 bg-white/5 px-5 py-4 text-lg outline-none placeholder:text-white/30 focus:border-signal"
          autoFocus
        />
      </form>
      <div className="mt-6 flex flex-wrap justify-center gap-2 text-xs font-mono text-white/60">
        {["Human expertise", "Original research", "Primary sources", "High-information content"].map((t) => (
          <span key={t} className="rounded-full border border-white/10 px-3 py-1">{t}</span>
        ))}
      </div>
      <div className="mt-10 w-full rounded-xl border border-white/10 bg-white/[0.02] p-4 text-left font-mono text-xs text-signal/90" aria-live="polite">
        {STAGES.map((s) => (
          <div key={s}>▸ {s}</div>
        ))}
        <p className="mt-2 text-white/40">Every result explains why it ranked: relevance, provenance, density, evidence, originality.</p>
      </div>
    </div>
  );
}
