import { useCallback, useEffect, useState } from "react";
import { Bot, CheckCircle2, ExternalLink, FlaskConical } from "lucide-react";
import type { Backend } from "../lib/api";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import type { SecretStatus } from "../lib/types";
import { SecretField } from "../pages/SettingsPage";

/** AI-codeerhulp met één klik (B180): Aider, Continue, Cline, Roo Code, OpenHands. Installeren alleen na een
 * klik en een bevestiging; de vaste opdracht staat erbij. Daarna controleert ARNET of het er echt is. */
export function CodeerHulp({ backend }: { backend: Backend }) {
  const list = usePolled(useCallback(() => backend.codeerhulpOverzicht(), [backend]), 60000);
  const [confirm, setConfirm] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [github, setGithub] = useState<SecretStatus | null>(null);
  const loadGithub = useCallback(() => {
    backend
      .secretStatus()
      .then((l) => setGithub(l.find((x) => x.name === "github_token") ?? null))
      .catch(() => setGithub(null));
  }, [backend]);
  useEffect(loadGithub, [loadGithub]);

  const [proef, setProef] = useState<{ ok: boolean; text: string } | null>(null);
  const [proefBusy, setProefBusy] = useState(false);
  const startProef = async () => {
    setProefBusy(true);
    setProef(null);
    try {
      const w = await backend.aiProefStarten();
      setProef({ ok: true, text: `Gestart: taak #${w.id} voor ${w.agent_name}. Volg het in Werkstroom; als de AI de test wil draaien, vraagt ARNET jouw goedkeuring.` });
    } catch (e) {
      setProef({ ok: false, text: errorText(e) });
    } finally {
      setProefBusy(false);
    }
  };

  const install = async (id: string) => {
    setConfirm(null);
    setBusy(id);
    setNote(null);
    try {
      setNote({ ok: true, text: await backend.codeerhulpInstalleren(id) });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
      await list.reload();
    }
  };

  return (
    <section className="card" aria-label="AI-codeerhulp">
      <div className="card-label">
        <Bot size={14} aria-hidden /> AI-codeerhulp
      </div>
      {!list.data ? (
        <p className="muted">{list.error ? `Niet te laden: ${list.error}` : "Controleren…"}</p>
      ) : (
        <table className="log-table">
          <tbody>
            {list.data.map((h) => (
              <tr key={h.id}>
                <td>
                  <b>{h.naam}</b>
                  <div className="card-note">
                    {h.wat} · {h.licentie}
                  </div>
                </td>
                <td>
                  {h.geinstalleerd ? (
                    <span className="badge ok">
                      <CheckCircle2 size={12} aria-hidden /> {h.detail || "geïnstalleerd"}
                    </span>
                  ) : h.soort === "handleiding" ? (
                    <a className="btn ghost small" href={h.opdracht} target="_blank" rel="noreferrer">
                      Handleiding <ExternalLink size={12} aria-hidden />
                    </a>
                  ) : h.kan_installeren ? (
                    confirm === h.id ? (
                      <span>
                        <button className="btn primary small" onClick={() => void install(h.id)}>
                          Ja, installeren
                        </button>{" "}
                        <button className="btn ghost small" onClick={() => setConfirm(null)}>
                          Annuleren
                        </button>
                        <div className="card-note">
                          Voert uit: <code>{h.opdracht}</code> (download van internet)
                        </div>
                      </span>
                    ) : (
                      <button className="btn small" disabled={busy !== null} onClick={() => setConfirm(h.id)} aria-label={`${h.naam} installeren`}>
                        {busy === h.id ? "Bezig…" : "Installeren"}
                      </button>
                    )
                  ) : (
                    <span className="muted small-text">Nodig: {h.nodig}</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {note && (
        <p className={note.ok ? "small-text" : "error-banner"} role="status">
          {note.text}
        </p>
      )}
      <div className="card-note">Sleutels voor de AI-dienst van een hulp stel je in die hulp zelf in; ARNET geeft ze niet door.</div>
      <div className="card-label spaced">
        <FlaskConical size={14} aria-hidden /> AI-proef: laat de AI een fout repareren
      </div>
      <div className="card-note">
        ARNET zet een klein proefproject klaar met één fout (in je projectmap, map <code>arnet-proef</code>) en geeft de QA-agent de opdracht die te repareren in een kopie.
        Je eigen projecten worden niet aangeraakt. Nodig: Node.js (LTS) en een AI die ARNET kan gebruiken, bijvoorbeeld Ollama met een sterk model.
      </div>
      <button className="btn small" disabled={proefBusy} onClick={() => void startProef()}>
        {proefBusy ? "Bezig…" : "AI-proef starten"}
      </button>
      {proef && (
        <p className={proef.ok ? "small-text" : "error-banner"} role="status" aria-label="Uitslag AI-proef">
          {proef.text}
        </p>
      )}
      <div className="card-label spaced">GitHub-sleutel (optioneel)</div>
      <div className="card-note">
        Voor privé-repositories en om agents (na jouw goedkeuring) een concept-pull request te laten maken. Gebruik een fine-grained sleutel met alleen jouw repositories en
        de rechten "Contents: lezen" en "Pull requests: lezen en schrijven". Zonder sleutel: alleen openbare repositories, en een link om de pull request zelf te maken.
      </div>
      {github && <SecretField status={github} onChanged={loadGithub} />}
    </section>
  );
}
