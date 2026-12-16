import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { Uitleg } from "../components/Uitleg";
import { errorText } from "../lib/api";
import { GROOT, grootteTekst } from "../lib/githubSoftware";
import type { GithubInstallatie, GithubKaart, GithubRepo } from "../lib/types";

/**
 * GitHub-software (B550, fase 1): software op GitHub zoeken en beoordelen. De kaart komt uit de kern
 * (github_software.rs), met eerlijke waarschuwingen; onbekend blijft "onbekend".
 * Fase 2 (B552): installeren áánvragen. Downloaden gebeurt pas na goedkeuring (github_install.rs), met
 * controlesom; een installatieprogramma opent alleen op een klik, met de gewone waarschuwingen van het systeem.
 */

const datum = (ts: string) => (ts ? ts.slice(0, 10) : "onbekend");

function RepoRij({ r, open, busy }: { r: GithubRepo; open: (n: string) => void; busy: boolean }) {
  return (
    <li className="cm-item" aria-label={r.full_name}>
      <div className="cm-item-head">
        <b>{r.full_name}</b>
        {r.archived && <span className="sw-st err">Gearchiveerd</span>}
      </div>
      <p className="small">{r.description || "Geen beschrijving"}</p>
      <p className="muted small">
        ★ {r.stars} · licentie: {r.license || "geen/onbekend"} · laatste wijziging: {datum(r.pushed_at)} · {r.language || "taal onbekend"} · releases: zie de kaart
      </p>
      <button className="btn small" disabled={busy} onClick={() => open(r.full_name)}>
        Bekijken
      </button>
    </li>
  );
}

const INSTALLATIEPROGRAMMA = ["msi", "exe", "msix", "dmg", "pkg", "deb", "rpm", "flatpak", "snap"];

function Aanvragen({ k, klaar }: { k: GithubKaart; klaar: () => void }) {
  const { backend } = useApp();
  const [waarom, setWaarom] = useState("");
  const [groot, setGroot] = useState(false);
  const [busy, setBusy] = useState(false);
  const [uitkomst, setUitkomst] = useState<{ ok: boolean; tekst: string } | null>(null);
  const keuze = k.keuze;
  if (!keuze) return <p className="muted small">Installeren kan niet: er is geen installatiebestand voor jouw computer.</p>;
  const isGroot = keuze.grootte > GROOT;
  const aanvragen = async () => {
    setBusy(true);
    setUitkomst(null);
    try {
      const i = await backend.githubInstallerenAanvragen(k.repo.full_name, waarom, groot);
      setUitkomst({ ok: true, tekst: `Aanvraag staat klaar bij Goedkeuringen (#${i.approval_id}). Er is nog niets gedownload.` });
      klaar();
    } catch (e) {
      setUitkomst({ ok: false, tekst: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="stack" aria-label="Installeren">
      <p className="small">
        <b>Installeren:</b> {keuze.naam} ({grootteTekst(keuze.grootte)}). Dit vraagt eerst jouw goedkeuring; pas daarna downloadt ARNET het bestand en controleert het.{" "}
        {keuze.soort === "appimage"
          ? "ARNET zet het daarna in je Apps; het programma start niet vanzelf."
          : INSTALLATIEPROGRAMMA.includes(keuze.soort)
            ? "Het installatieprogramma opent pas als jij erop klikt, met de gewone waarschuwingen van je systeem."
            : "Een archief pakt ARNET niet uit en voert niets uit."}
      </p>
      <input aria-label="Waarvoor heb je het nodig? (optioneel)" placeholder="Waarvoor heb je het nodig? (optioneel)" value={waarom} maxLength={300} onChange={(e) => setWaarom(e.target.value)} />
      {isGroot && (
        <label className="small">
          <input type="checkbox" checked={groot} onChange={(e) => setGroot(e.target.checked)} /> Dit is een grote download ({grootteTekst(keuze.grootte)}). Ik weet dat dit lang kan duren en ruimte kost.
        </label>
      )}
      <div className="row">
        <button className="btn small primary" disabled={busy || (isGroot && !groot)} onClick={() => void aanvragen()}>
          {busy ? "Bezig…" : "Installeren aanvragen"}
        </button>
      </div>
      {uitkomst && (
        <p className={uitkomst.ok ? "cm-ok" : "error-banner"} role={uitkomst.ok ? "status" : "alert"}>
          {uitkomst.tekst}
        </p>
      )}
    </div>
  );
}

const STATUS: Record<GithubInstallatie["status"], string> = {
  wacht_op_goedkeuring: "Wacht op jouw goedkeuring",
  afgewezen: "Afgewezen",
  wachtrij: "Goedgekeurd; de download start zo",
  downloaden: "Downloaden",
  gedownload: "Gedownload",
  geopend: "Installatieprogramma geopend; nog niet gecontroleerd",
  geinstalleerd: "Geïnstalleerd",
  mislukt: "Mislukt",
  geannuleerd: "Geannuleerd",
};

function controleTekst(i: GithubInstallatie): string | null {
  if (i.controle === "gecontroleerd") return "SHA-256 gecontroleerd: het bestand is gelijk aan wat de maker opgaf.";
  if (i.controle === "niet_te_controleren") return "Niet te controleren: de release geeft geen controlesom.";
  return null;
}

function Installaties({ lijst, opnieuw }: { lijst: GithubInstallatie[]; opnieuw: () => void }) {
  const { backend } = useApp();
  const [fout, setFout] = useState<string | null>(null);
  const doe = async (f: () => Promise<unknown>) => {
    setFout(null);
    try {
      await f();
    } catch (e) {
      setFout(errorText(e));
    } finally {
      opnieuw();
    }
  };
  if (!lijst.length) return null;
  return (
    <section className="card stack" aria-label="Installaties">
      <h2 className="section-title">Installaties van GitHub</h2>
      {fout && (
        <p className="error-banner" role="alert">
          {fout}
        </p>
      )}
      <ul className="cm-list">
        {lijst.map((i) => {
          const pct = i.status === "downloaden" && i.grootte > 0 ? Math.min(99, Math.floor((i.gedaan / i.grootte) * 100)) : null;
          const ctl = controleTekst(i);
          return (
            <li key={i.id} className="cm-item" aria-label={`Installatie ${i.repo}`}>
              <div className="cm-item-head">
                <b>
                  {i.repo} {i.tag}
                </b>
                <span className={`sw-st ${i.status === "mislukt" ? "err" : ""}`}>{STATUS[i.status] ?? i.status}</span>
              </div>
              <p className="small">
                {i.bestand} ({grootteTekst(i.grootte)}) · aangevraagd door {i.wie}
                {i.waarom ? ` · waarom: ${i.waarom}` : ""}
              </p>
              {pct !== null && (
                <p className="small">
                  {grootteTekst(i.gedaan)} van {grootteTekst(i.grootte)} ({pct}%)
                </p>
              )}
              {ctl && <p className="small">{ctl}</p>}
              {i.status === "gedownload" && !INSTALLATIEPROGRAMMA.includes(i.soort) && <p className="small">Archief bewaard; ARNET pakt het niet uit en voert niets uit.</p>}
              {i.status === "geinstalleerd" && <p className="cm-ok small">Staat in Apps{i.app ? ` als ${i.app}` : ""}. Het programma is niet gestart.</p>}
              {i.fout && <p className={i.status === "mislukt" ? "error-banner small" : "muted small"}>{i.fout}</p>}
              <div className="row">
                {["wacht_op_goedkeuring", "wachtrij", "downloaden"].includes(i.status) && (
                  <button className="btn small ghost" onClick={() => void doe(() => backend.githubInstallatieAnnuleren(i.id))}>
                    Annuleren
                  </button>
                )}
                {["gedownload", "geopend"].includes(i.status) && INSTALLATIEPROGRAMMA.includes(i.soort) && (
                  <button className="btn small primary" onClick={() => void doe(() => backend.githubInstallatieprogrammaOpenen(i.id))}>
                    Installatieprogramma openen
                  </button>
                )}
                {i.status === "geopend" && (
                  <button className="btn small" onClick={() => void doe(() => backend.githubInstallatieControleren(i.id))}>
                    Controleren
                  </button>
                )}
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function Kaart({ k, aangevraagd }: { k: GithubKaart; aangevraagd: () => void }) {
  const { backend, askAria } = useApp();
  const r = k.repo;
  return (
    <section className="card stack" aria-label={`Kaart ${r.full_name}`}>
      <h2 className="section-title">{r.full_name}</h2>
      <p>{r.description || "Geen beschrijving"}</p>
      <ul className="small cn-routes">
        <li>
          <b>Maker:</b> {k.maker || "onbekend"} ({k.maker_soort})
        </li>
        <li>
          <b>Licentie:</b> {r.license || "geen/onbekend"} — {k.licentie_soort}: {k.licentie_uitleg}
        </li>
        <li>
          <b>Populariteit:</b> ★ {r.stars} · laatste wijziging {datum(r.pushed_at)}
        </li>
        <li>
          <b>Gekozen release:</b>{" "}
          {k.release ? `${k.release.tag || "onbekend"}${k.release.voorlopig ? " (voorlopig)" : ""} van ${datum(k.release.gepubliceerd)}` : "geen"}
        </li>
        <li>
          <b>Systemen:</b> {k.systemen.length ? k.systemen.join(", ") : "geen installatiebestand gevonden"}
        </li>
        <li>
          <b>Voor jouw computer ({k.systeem}):</b> {k.keuze ? `${k.keuze.naam} (${grootteTekst(k.keuze.grootte)})` : "geen geschikt bestand"}
        </li>
        {k.testversie && (
          <li>
            <b>Nieuwere voorlopige versie:</b> {k.testversie.tag || "onbekend"} van {datum(k.testversie.gepubliceerd)}
            {k.testversie_keuze ? ` — ${k.testversie_keuze.naam} (${grootteTekst(k.testversie_keuze.grootte)})` : ""}
          </li>
        )}
        <li>
          <b>Controlesom:</b> {k.controlesom}
          <Uitleg term="een controlesom">Een vingerafdruk van het bestand. Klopt die na het downloaden, dan is het bestand onderweg niet veranderd.</Uitleg>
        </li>
        <li>
          <b>Ondertekening:</b> {k.ondertekening}
        </li>
      </ul>
      {k.waarschuwingen.length > 0 ? (
        <div role="alert" aria-label="Waarschuwingen">
          <b>Let op:</b>
          <ul className="small">
            {k.waarschuwingen.map((w) => (
              <li key={w.code}>{w.tekst}</li>
            ))}
          </ul>
        </div>
      ) : (
        <p className="cm-ok">Geen waarschuwingen gevonden.</p>
      )}
      <p className="muted small">
        Niet gecontroleerd: of de software veilig is, wat hij op je computer doet, en of de maker te vertrouwen is. Opgehaald bij GitHub op {k.opgehaald}.
      </p>
      <Aanvragen k={k} klaar={aangevraagd} />
      <div className="row">
        <button className="btn small" onClick={() => askAria(`Leg in gewone taal uit wat ${r.full_name} op GitHub is en of je het zou aanraden. Gebruik github.kaart en verzin niets: onbekend is onbekend.`)}>
          Vraag ARIA om uitleg
        </button>
        <button className="btn small ghost" onClick={() => void backend.openLink(r.url)}>
          Openen op GitHub
        </button>
      </div>
    </section>
  );
}

export function GitHub() {
  const { backend } = useApp();
  const [q, setQ] = useState("");
  const [taal, setTaal] = useState("");
  const [lijst, setLijst] = useState<GithubRepo[] | null>(null);
  const [kaart, setKaart] = useState<GithubKaart | null>(null);
  const [busy, setBusy] = useState(false);
  const [fout, setFout] = useState<string | null>(null);
  const [installaties, setInstallaties] = useState<GithubInstallatie[]>([]);
  const laad = useCallback(() => {
    backend.githubInstallaties().then(setInstallaties, () => undefined);
  }, [backend]);
  const loopt = installaties.some((i) => ["wacht_op_goedkeuring", "wachtrij", "downloaden"].includes(i.status));
  useEffect(() => {
    laad();
    if (!loopt) return;
    const t = setInterval(laad, 2000);
    return () => clearInterval(t);
  }, [laad, loopt]);

  const zoeken = async () => {
    setBusy(true);
    setFout(null);
    setKaart(null);
    try {
      setLijst(await backend.githubZoeken(q, taal));
    } catch (e) {
      setFout(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const open = async (naam: string) => {
    setBusy(true);
    setFout(null);
    try {
      setKaart(await backend.githubKaart(naam));
    } catch (e) {
      setFout(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="stack" role="region" aria-label="GitHub">
      <p className="lead">
        Zoek programma's op GitHub en bekijk vóór je iets installeert wie het maakt, welke licentie het heeft en of er een versie voor jouw computer is.
      </p>
      <p className="muted small">
        Zoeken en bekijken is alleen lezen. Installeren kan alleen na jouw goedkeuring. Zonder GitHub-account kun je ongeveer 60 keer per uur iets opvragen.
        <Uitleg term="GitHub">Een website waar makers hun programma's en broncode delen. Iedereen kan er iets op zetten; GitHub controleert niet of software veilig is.</Uitleg>
      </p>
      <form
        className="row"
        onSubmit={(e) => {
          e.preventDefault();
          void zoeken();
        }}
      >
        <input aria-label="Zoeken op GitHub" placeholder="Bijv. foto bewerken, notities, markdown editor" value={q} onChange={(e) => setQ(e.target.value)} />
        <input aria-label="Programmeertaal (optioneel)" placeholder="Taal (optioneel)" value={taal} onChange={(e) => setTaal(e.target.value)} style={{ maxWidth: 160 }} />
        <button className="btn primary" type="submit" disabled={busy || q.trim().length < 2}>
          {busy ? "Bezig…" : "Zoeken"}
        </button>
      </form>
      {fout && (
        <p className="error-banner" role="alert">
          {fout}
        </p>
      )}
      {kaart && <Kaart k={kaart} aangevraagd={laad} />}
      <Installaties lijst={installaties} opnieuw={laad} />
      {lijst && lijst.length === 0 && <p className="muted">Niets gevonden. Probeer andere woorden.</p>}
      {lijst && lijst.length > 0 && (
        <ul className="cm-list" aria-label="Zoekresultaten">
          {lijst.map((r) => (
            <RepoRij key={r.full_name} r={r} open={(n) => void open(n)} busy={busy} />
          ))}
        </ul>
      )}
    </div>
  );
}
