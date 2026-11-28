import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { ArrowLeft, Bot, ChevronDown, Cog, HardDriveDownload, Plug, Search, ShieldCheck, SlidersHorizontal, type LucideIcon } from "lucide-react";

/**
 * Instellingen in zes tegels (B96, UX-opdracht stap 2). Alleen de indeling verandert: elk bestaand
 * blok blijft precies hetzelfde en bewaart zijn gegevens zoals voorheen. Een link vanaf een andere
 * pagina (bijv. "Koppelen bij Instellingen" bij Webshop) opent meteen de juiste tegel bij het blok.
 */
export type SettingsCat = "algemeen" | "ai" | "apps" | "opslag" | "privacy" | "geavanceerd";

export const CATS: { id: SettingsCat; label: string; text: string; icon: LucideIcon }[] = [
  { id: "algemeen", label: "Algemeen", text: "Weergave, thema, meldingen en updates", icon: SlidersHorizontal },
  { id: "ai", label: "AI & Agents", text: "Welke AI je gebruikt en hoe agents werken", icon: Bot },
  { id: "apps", label: "Apps & Accounts", text: "Webshop, e-mail, account en bedrijfsgegevens", icon: Plug },
  { id: "opslag", label: "Downloads & Opslag", text: "Modellen, downloads en bestanden", icon: HardDriveDownload },
  { id: "privacy", label: "Privacy & Beveiliging", text: "Back-ups, sleutels en toegang", icon: ShieldCheck },
  { id: "geavanceerd", label: "Geavanceerd", text: "Database, proxy en technische opties", icon: Cog },
];

/** Elk blok: tegel, titel en zoekwoorden (in gewone taal, ook Engels). */
export const SECTIONS: Record<string, { cat: SettingsCat; title: string; keywords: string }> = {
  weergave: { cat: "algemeen", title: "Weergave", keywords: "tekstgrootte lettergrootte letters groter kleiner leesbaar thema donker licht naam assistent ruimte compact beweging animatie standaard herstellen taal language engels arabisch tijdzone" },
  algemeen: { cat: "algemeen", title: "Demo en eenvoudige modus", keywords: "demo voorbeeld eenvoudig simpel modus wissen" },
  editie: { cat: "algemeen", title: "Editie", keywords: "editie e-commerce business marketing creators developer education" },
  meldingen: { cat: "algemeen", title: "Meldingen", keywords: "melding whatsapp telegram ntfy e-mail stille uren briefing notificatie" },
  updates: { cat: "algemeen", title: "Updates", keywords: "update nieuwe versie bijwerken installeren licenties licentie vermeldingen open source over" },
  "ai-aanbieder": { cat: "ai", title: "AI-aanbieder", keywords: "ai model ollama openai claude gemini mistral openrouter groq deepseek grok sleutel api" },
  "ai-modellen": { cat: "ai", title: "AI-modellen: wat werkt nu", keywords: "ai model modellen gekoppeld werkt controleren gezondheid status sleutel geweigerd tegoed ollama overnemen" },
  stemmen: { cat: "ai", title: "Voice Library (stemmen)", keywords: "stem stemmen voice library elevenlabs piper voorlezen documentary jarvis atlas aria sophia cinematic casual spraak" },
  aria: { cat: "ai", title: "ARIA-acties", keywords: "aria acties openen navigeren mappen websites browser meta ads campagnes spraak opdracht computer broncode source code arnetos code map github leessleutel" },
  computer: { cat: "ai", title: "Computertoegang (mappen en programma's)", keywords: "computer toegang mappen map bestanden files lezen wijzigen schrijven programma opdrachten git npm python reservekopie terugzetten access" },
  achtergrond: { cat: "ai", title: "Achtergrond", keywords: "achtergrond doorwerken klok tray starten inloggen autostart" },
  projecten: { cat: "ai", title: "Projecten (engineering-team)", keywords: "projecten map code engineering developer" },
  webshop: { cat: "apps", title: "Webshop (Shopify)", keywords: "shopify webshop winkel token koppelen bol bol.com woocommerce wordpress" },
  account: { cat: "apps", title: "ARNET-account", keywords: "account inloggen uitloggen team rol" },
  facturen: { cat: "apps", title: "Facturen: bedrijfsgegevens en e-mail", keywords: "factuur bedrijf kvk btw iban smtp e-mail wachtwoord afzender" },
  klantenservice: { cat: "apps", title: "Klantenservice (inkomende e-mail)", keywords: "klantenservice imap inbox mail lezen" },
  livestream: { cat: "apps", title: "Livestream", keywords: "livestream obs twitch youtube stream" },
  dropshipping: { cat: "apps", title: "Dropshipping", keywords: "dropshipping leverancier marge" },
  marketing: { cat: "apps", title: "Marketing (Meta-advertenties)", keywords: "marketing meta facebook advertentie ads" },
  opslag: { cat: "opslag", title: "Downloads en opslag", keywords: "download model opslag bestanden schijf ruimte spraak whisper" },
  backup: { cat: "privacy", title: "Back-up", keywords: "back-up backup herstellen terugzetten veilig" },
  geheugen: { cat: "privacy", title: "Geheugen van je agents", keywords: "geheugen kennis onthouden exporteren wissen verwijderen privacy agents" },
  sleutels: { cat: "privacy", title: "Sleutels en toegang", keywords: "sleutel keyring wachtwoord privacy beveiliging toegang ai-koppeling mcp" },
  database: { cat: "geavanceerd", title: "Database (Supabase)", keywords: "supabase database cloud" },
  netwerk: { cat: "geavanceerd", title: "Netwerk (proxy)", keywords: "proxy netwerk bedrijf internet" },
};

/** Oude doelen (bijv. "weergave") blijven werken; een onbekend doel opent de tegels. */
export function sectionFor(focus: string | null): string | null {
  return focus && focus in SECTIONS ? focus : null;
}

export function matches(id: string, query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return false;
  const s = SECTIONS[id];
  const cat = CATS.find((c) => c.id === s.cat)!;
  const hay = `${s.title} ${s.keywords} ${cat.label}`.toLowerCase();
  return q.split(/\s+/).every((w) => hay.includes(w));
}

interface Nav {
  cat: SettingsCat | null;
  query: string;
  focus: string | null;
}
export const SettingsNav = createContext<Nav>({ cat: null, query: "", focus: null });

/** Het eerste blok van een tegel staat open; de rest is ingeklapt (B220: korte pagina's, niet eindeloos scrollen). */
export function firstOf(cat: SettingsCat): string | undefined {
  return Object.keys(SECTIONS).find((k) => SECTIONS[k].cat === cat);
}

/**
 * Eén blok van Instellingen: alleen zichtbaar in zijn tegel of als het bij de zoekvraag past.
 * B220: elk blok is inklapbaar. Open: het eerste blok van de tegel, een blok waar een link naartoe
 * wijst (focus) en alle blokken die bij een zoekvraag passen. Ingeklapt blijft alles bewaard en werkend.
 */
export function Sec({ id, children }: { id: string; children: ReactNode }) {
  const { cat, query, focus } = useContext(SettingsNav);
  const ref = useRef<HTMLDetailsElement>(null);
  const searching = query.trim().length > 0;
  const visible = searching ? matches(id, query) : cat === SECTIONS[id].cat;
  const [open, setOpen] = useState(() => searching || focus === id || firstOf(SECTIONS[id].cat) === id);
  useEffect(() => {
    if (searching || focus === id) setOpen(true);
  }, [searching, focus, id]);
  useEffect(() => {
    if (visible && focus === id) ref.current?.scrollIntoView?.({ block: "start" });
  }, [visible, focus, id]);
  if (!visible) return null;
  return (
    <details ref={ref} className="settings-sec" data-section={id} open={open} onToggle={(e) => setOpen((e.currentTarget as HTMLDetailsElement).open)}>
      <summary className="settings-sum">
        <b>{SECTIONS[id].title}</b>
        <ChevronDown size={18} aria-hidden className="settings-chev" />
      </summary>
      <div className="settings-body">{children}</div>
    </details>
  );
}

/** Bovenkant van Instellingen: zoeken, de zes tegels of de terugknop. */
export function SettingsHeader({ cat, query, onCat, onQuery, onReset }: { cat: SettingsCat | null; query: string; onCat: (c: SettingsCat | null) => void; onQuery: (q: string) => void; onReset: () => void }) {
  const searching = query.trim().length > 0;
  const hits = searching ? Object.keys(SECTIONS).filter((id) => matches(id, query)).length : 0;
  const current = CATS.find((c) => c.id === cat);
  return (
    <div className="settings-head stack">
      <label className="settings-search">
        <Search size={17} aria-hidden />
        <input type="search" aria-label="Zoek in instellingen" placeholder="Zoek in instellingen…" value={query} onChange={(e) => onQuery(e.target.value)} />
      </label>
      {searching ? (
        <p className="muted" role="status">
          {hits ? `${hits} onderdeel/onderdelen gevonden` : "Niets gevonden. Probeer een ander woord, bijvoorbeeld \"thema\", \"shopify\" of \"proxy\"."}
        </p>
      ) : current ? (
        <div className="row">
          <button className="btn ghost small" onClick={() => onCat(null)}>
            <ArrowLeft size={15} aria-hidden /> Alle instellingen
          </button>
          <h2 className="settings-cat-title">{current.label}</h2>
        </div>
      ) : (
        <>
          <div className="settings-tiles">
            {CATS.map((c) => (
              <button key={c.id} className="settings-tile" onClick={() => onCat(c.id)}>
                <c.icon size={26} aria-hidden />
                <span>
                  <b>{c.label}</b>
                  <small>{c.text}</small>
                </span>
              </button>
            ))}
          </div>
          <div className="row">
            <button className="btn ghost" onClick={onReset}>
              Herstel standaardinstellingen
            </button>
          </div>
        </>
      )}
    </div>
  );
}
