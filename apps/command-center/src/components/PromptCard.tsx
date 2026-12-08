import { Check, Copy, Mail, MessageSquareText, Pencil, Play, Sparkles } from "lucide-react";
import { createContext, useContext, useEffect, useState } from "react";

/**
 * B415: hoe een prompt uitgevoerd wordt. De chat geeft dit mee; zonder (bijv. in een rapport) is er geen knop
 * Uitvoeren, alleen Kopiëren en Bewerken.
 */
export interface PromptRunner {
  run: (prompt: string) => void;
  busy: boolean;
}
export const PromptRunContext = createContext<PromptRunner | null>(null);

/** B415: de tekst die de chat naar ARIA stuurt als je op Uitvoeren klikt (de kern herkent dit begin). */
export const RUN_PREFIX = "Voer deze prompt uit:";
export const runMessage = (prompt: string) => `${RUN_PREFIX}\n\n${prompt.trim()}`;
/** Zelfde grens als een gewoon bericht (`assistent::MAX_TEXT`). */
export const MAX_MESSAGE = 4000;

/** B415/B416: welke kaart hoort bij een codeblok-taal: een prompt, een e-mail of een andere tekst om te versturen. */
export type TextKind = "prompt" | "mail" | "tekst";
export function textKind(lang: string): TextKind | null {
  const l = lang.trim().toLowerCase();
  if (l === "prompt") return "prompt";
  if (l === "mail" || l === "email" || l === "e-mail") return "mail";
  if (l === "tekst" || l === "bericht" || l === "message") return "tekst";
  return null;
}

/** B416: "Onderwerp: …" (of "Subject: …") op de eerste regel van een mail apart, de rest is de tekst zelf. */
export function splitMail(text: string): { subject: string | null; body: string } {
  const m = /^\s*(?:onderwerp|subject)\s*:\s*(.+)\n+/i.exec(text);
  return m ? { subject: m[1].trim(), body: text.slice(m[0].length) } : { subject: null, body: text };
}

const LABEL: Record<TextKind, string> = { prompt: "Prompt", mail: "E-mail", tekst: "Tekst" };
const ICON = { prompt: Sparkles, mail: Mail, tekst: MessageSquareText };

function useCopy() {
  const [copied, setCopied] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const copy = async (what: string, value: string) => {
    try {
      await navigator.clipboard?.writeText(value);
      setCopied(what);
      setFailed(false);
      setTimeout(() => setCopied(null), 1800);
    } catch {
      setFailed(true);
    }
  };
  return { copied, failed, copy };
}

/**
 * B415/B416: een tekst die ARIA voor je opstelde, als venster in de chat (zoals bij ChatGPT):
 * - prompt (```prompt): Bewerken, Kopiëren en Uitvoeren. Uitvoeren stuurt de (aangepaste) prompt rechtstreeks naar
 *   ARIA, niet langs de vaste opdrachten: tekst in een prompt start nooit zelf een ARNET-handeling.
 * - e-mail (```mail) of andere tekst om te versturen (```tekst): alleen wat naar de ontvanger gaat, met Kopiëren
 *   (en bij een mail het onderwerp apart). Uitleg voor jou staat buiten het venster, in de chat.
 */
export function TextCard({ text, kind }: { text: string; kind: TextKind }) {
  const runner = useContext(PromptRunContext);
  const [value, setValue] = useState(text.replace(/\n+$/, ""));
  const [edited, setEdited] = useState(false);
  // Tijdens het schrijven groeit de tekst nog: volg hem tot de gebruiker hem zelf aanpast.
  useEffect(() => {
    if (!edited) setValue(text.replace(/\n+$/, ""));
  }, [text, edited]);
  const [editing, setEditing] = useState(false);
  const [ran, setRan] = useState(false);
  const { copied, failed, copy } = useCopy();
  const empty = !value.trim();
  const canRun = kind === "prompt" && !!runner;
  const tooLong = canRun && runMessage(value).length > MAX_MESSAGE;
  const mail = kind === "mail" ? splitMail(value) : null;
  const toCopy = mail ? mail.body : value;
  const Icon = ICON[kind];
  const run = () => {
    if (!runner || runner.busy || empty || tooLong) return;
    setEditing(false);
    setRan(true);
    runner.run(value);
  };
  return (
    <figure className={`cb text-card text-card-${kind}`} aria-label={LABEL[kind]}>
      <figcaption className="cb-head">
        <span className="cb-lang">
          <Icon size={15} aria-hidden /> {LABEL[kind]}
        </span>
        <span className="prompt-actions">
          <button type="button" className="cb-btn" aria-pressed={editing} onClick={() => setEditing((e) => !e)} title={editing ? "Klaar met bewerken" : "Tekst aanpassen"}>
            {editing ? <Check size={15} aria-hidden /> : <Pencil size={15} aria-hidden />}
            <span>{editing ? "Klaar" : "Bewerken"}</span>
          </button>
          {mail?.subject && (
            <button type="button" className="cb-btn" onClick={() => void copy("onderwerp", mail.subject!)} aria-label={copied === "onderwerp" ? "Onderwerp gekopieerd" : "Onderwerp kopiëren"}>
              {copied === "onderwerp" ? <Check size={15} aria-hidden /> : <Copy size={15} aria-hidden />}
              <span>{copied === "onderwerp" ? "Gekopieerd" : "Onderwerp"}</span>
            </button>
          )}
          <button
            type="button"
            className="cb-btn"
            onClick={() => void copy("tekst", toCopy.trim())}
            aria-label={copied === "tekst" ? "Gekopieerd" : `${LABEL[kind]} kopiëren`}
            title={failed ? "Kopiëren lukte niet in dit venster" : mail?.subject ? "Kopieer de tekst van de mail (zonder onderwerp)" : "Kopiëren"}
          >
            {copied === "tekst" ? <Check size={15} aria-hidden /> : <Copy size={15} aria-hidden />}
            <span>{copied === "tekst" ? "Gekopieerd" : failed ? "Lukte niet" : "Kopiëren"}</span>
          </button>
          {canRun && (
            <button
              type="button"
              className="cb-btn prompt-run"
              onClick={run}
              disabled={runner!.busy || empty || tooLong}
              aria-label="Prompt uitvoeren"
              title={tooLong ? `Te lang om uit te voeren (max. ${MAX_MESSAGE} tekens); kopieer hem of maak hem korter` : runner!.busy ? "ARIA is nog bezig" : "ARIA voert deze prompt nu uit"}
            >
              <Play size={14} aria-hidden />
              <span>{ran ? "Opnieuw uitvoeren" : "Uitvoeren"}</span>
            </button>
          )}
        </span>
      </figcaption>
      {editing ? (
        <textarea
          className="prompt-edit"
          aria-label={`${LABEL[kind]} bewerken`}
          value={value}
          onChange={(e) => {
            setEdited(true);
            setValue(e.target.value);
          }}
          rows={Math.min(18, Math.max(5, value.split("\n").length + 1))}
        />
      ) : (
        <div className="prompt-body" tabIndex={0}>
          {mail?.subject && (
            <div className="mail-subject">
              <span className="mail-subject-label">Onderwerp</span> {mail.subject}
            </div>
          )}
          {mail ? mail.body : value}
        </div>
      )}
      {tooLong && <p className="prompt-note">Te lang om hier uit te voeren (max. {MAX_MESSAGE} tekens). Kopieer hem of maak hem korter via Bewerken.</p>}
    </figure>
  );
}

/** B415: een prompt van ARIA (```prompt). */
export function PromptCard({ text }: { text: string }) {
  return <TextCard text={text} kind="prompt" />;
}
