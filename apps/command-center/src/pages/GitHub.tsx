import { useState } from "react";
import { useApp } from "../App";
import { Uitleg } from "../components/Uitleg";
import { errorText } from "../lib/api";
import { grootteTekst } from "../lib/githubSoftware";
import type { GithubKaart, GithubRepo } from "../lib/types";

/**
 * GitHub-software (B550, fase 1): software op GitHub zoeken en beoordelen. Alleen lezen: dit scherm
 * downloadt en installeert niets. De kaart komt uit de kern (github_software.rs), met eerlijke
 * waarschuwingen; onbekend blijft "onbekend".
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

function Kaart({ k }: { k: GithubKaart }) {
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
        Installeren komt in een volgende stap en kan dan alleen met jouw goedkeuring.
      </p>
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
        Alleen lezen: hier wordt niets gedownload of geïnstalleerd. Zonder GitHub-account kun je ongeveer 60 keer per uur iets opvragen.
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
      {kaart && <Kaart k={kaart} />}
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
