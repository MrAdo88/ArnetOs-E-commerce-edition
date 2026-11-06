import { useEffect, useState, type ReactNode } from "react";
import { Check, ExternalLink, X } from "lucide-react";
import { useApp } from "../App";
import { BrandIcon } from "./BrandIcon";

/**
 * Koppelwizard (B97, UX-opdracht stap 3): per app in vijf stappen koppelen, met de échte manier
 * van koppelen. Inloggen bij de app zelf (officieel, OAuth) heet zo; een sleutel of webhook-adres
 * plakken heet ook zo, nooit "met één klik". Sleutels gaan alleen naar de keyring.
 */
export type ConnectMethod = "oauth" | "sleutel" | "webhook";

export interface ConnectGuide {
  id: string;
  name: string;
  brands: string[];
  /** Eén zin op de kaart. */
  short: string;
  method: ConnectMethod;
  /** Wat ARNET met deze app kan. */
  can: string[];
  /** Welke rechten ARNET vraagt, in gewone taal. */
  rights: string[];
  /** Voorbereiden bij de app zelf, met officiële links. */
  prepare: { text: string; link?: { label: string; url: string } }[];
  /** Wat je daarna kunt doen. */
  next: string;
}

export const METHOD_TEXT: Record<ConnectMethod, string> = {
  oauth: "Inloggen bij de app zelf (officieel, OAuth): je wachtwoord komt nooit in ARNET.",
  sleutel: "Een sleutel uit de app plakken. ARNET bewaart hem alleen in de beveiligde opslag van je computer (keyring).",
  webhook: "Een webhook-adres uit de app plakken. ARNET bewaart het alleen in de keyring (het adres is geheim).",
};

export const GUIDES: Record<string, ConnectGuide> = {
  google: {
    id: "google",
    name: "Google: Gmail, Agenda en Drive",
    brands: ["google"],
    short: "Mail lezen en beantwoorden, afspraken en bestanden.",
    method: "oauth",
    can: ["Ongelezen mail lezen en een antwoord laten schrijven", "Je agenda lezen en een afspraak voorstellen", "Bestanden uit Drive in de Learning Studio zetten"],
    rights: ["Lezen: mail, agenda en Drive", "Versturen en afspraken maken: alleen na jouw goedkeuring, per keer"],
    prepare: [
      { text: "Gebruik hetzelfde Google Cloud-project als voor YouTube (client-ID en -secret bij Groei → YouTube koppelen)." },
      { text: "Zet daar de Gmail-, Calendar- en Drive-API aan.", link: { label: "API-bibliotheek openen", url: "https://console.cloud.google.com/apis/library" } },
      { text: "Voeg jezelf toe als testgebruiker op het toestemmingsscherm.", link: { label: "Toestemmingsscherm openen", url: "https://console.cloud.google.com/apis/credentials/consent" } },
    ],
    next: "Ga naar Mail of Agenda hieronder, of vraag ARIA \"wat staat er in mijn inbox?\".",
  },
  microsoft: {
    id: "microsoft",
    name: "Microsoft: Outlook, Agenda en OneDrive",
    brands: ["microsoft"],
    short: "Outlook-mail, agenda en OneDrive-bestanden.",
    method: "oauth",
    can: ["Ongelezen Outlook-mail lezen en beantwoorden", "Je Outlook-agenda lezen en een afspraak voorstellen", "Bestanden uit OneDrive in de Learning Studio zetten"],
    rights: ["Lezen: mail, agenda en OneDrive", "Versturen en afspraken maken: alleen na jouw goedkeuring, per keer"],
    prepare: [
      {
        text: "Maak een gratis app-registratie: accounttype \"persoonlijke én werk-/schoolaccounts\", platform \"Mobiele en desktoptoepassingen\", omleiding http://localhost.",
        link: { label: "Microsoft Entra openen", url: "https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade" },
      },
      { text: "Kopieer de toepassings-ID (client-ID); die vul je in de volgende stap in." },
    ],
    next: "Ga naar Mail of Agenda hieronder, of vraag ARIA om je mail.",
  },
  meta: {
    id: "meta",
    name: "Instagram en Facebook",
    brands: ["instagram", "facebook"],
    short: "Posts plannen op je Facebook-pagina en Instagram.",
    method: "sleutel",
    can: ["Posts uit de contentkalender inplannen op Facebook en Instagram"],
    rights: ["Plaatsen: alleen na jouw goedkeuring, per post", "Instagram moet een bedrijfs- of creatoraccount zijn dat aan je pagina hangt"],
    prepare: [
      { text: "Maak een Meta-app met de rechten pages_manage_posts, pages_read_engagement, instagram_basic en instagram_content_publish.", link: { label: "Meta for Developers openen", url: "https://developers.facebook.com/apps/" } },
      { text: "Maak een paginasleutel (Page access token) en zoek het ID van je Facebook-pagina op.", link: { label: "Graph API Explorer openen", url: "https://developers.facebook.com/tools/explorer/" } },
    ],
    next: "Plan een post in de Contentkalender; hij wacht dan op jouw goedkeuring.",
  },
  notion: {
    id: "notion",
    name: "Notion",
    brands: ["notion"],
    short: "Pagina's zoeken en nieuwe pagina's maken.",
    method: "sleutel",
    can: ["Pagina's zoeken en in de Learning Studio zetten", "Een nieuwe pagina maken (na jouw goedkeuring)"],
    rights: ["Alleen de pagina's die jij zelf met de integratie deelt"],
    prepare: [
      { text: "Maak een interne integratie en kopieer de sleutel.", link: { label: "Notion-integraties openen", url: "https://www.notion.so/my-integrations" } },
      { text: "Deel daarna in Notion de pagina's die ARNET mag zien met die integratie (••• → Verbindingen)." },
    ],
    next: "Zoek een pagina bij \"Bestanden en Notion\" hieronder.",
  },
  shopify: {
    id: "shopify",
    name: "Shopify",
    brands: ["shopify"],
    short: "Bestellingen, producten en voorraad van je webshop.",
    method: "sleutel",
    can: ["Bestellingen, omzet, producten en voorraad lezen", "Cijfers op het Dashboard en in Finance"],
    rights: ["Alleen lezen (read_orders, read_products, read_inventory); ARNET wijzigt niets in je winkel"],
    prepare: [
      { text: "Maak in je Shopify-beheer een eigen app (Instellingen → Apps → Apps ontwikkelen) met alleen leesrechten en installeer hem.", link: { label: "Uitleg van Shopify openen", url: "https://help.shopify.com/en/manual/apps/app-types/custom-apps" } },
      { text: "Kopieer de Admin API-toegangssleutel (begint met shpat_) en je winkeladres (jouwwinkel.myshopify.com)." },
    ],
    next: "Bekijk Webshop of het Dashboard: daar staan nu je echte cijfers.",
  },
  webhook: {
    id: "webhook",
    name: "Zapier, Make en n8n",
    brands: ["zapier", "make", "n8n"],
    short: "Via een webhook duizenden andere apps bereiken.",
    method: "webhook",
    can: ["Gegevens naar Google Sheets, Slack, Trello, HubSpot en meer sturen via je eigen zap of scenario"],
    rights: ["Versturen: alleen na jouw goedkeuring, per bericht", "Hooguit 5 webhook-adressen"],
    prepare: [
      { text: "Zapier: maak een zap met \"Webhooks by Zapier → Catch Hook\".", link: { label: "Zapier openen", url: "https://zapier.com/apps/webhook/integrations" } },
      { text: "Make: maak een scenario met \"Webhooks → Custom webhook\".", link: { label: "Uitleg van Make openen", url: "https://www.make.com/en/help/tools/webhooks" } },
      { text: "n8n: gebruik een \"Webhook\"-stap en kopieer de productie-URL.", link: { label: "Uitleg van n8n openen", url: "https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook/" } },
    ],
    next: "Laat een agent of ARIA iets naar je webhook sturen; dat wacht dan op jouw goedkeuring.",
  },
};

const STEPS = ["Wat ARNET kan", "Voorbereiden", "Koppelen", "Controleren", "Klaar"];

/** De kaart van één app: logo, korte uitleg, status en de knop om te koppelen. */
export function ConnectCard({ guide, status, account, actions, wizard }: { guide: ConnectGuide; status: "verbonden" | "niet" | "ingesteld"; account?: string; actions?: ReactNode; wizard: ReactNode }) {
  return (
    <div className="card stack connect-card" role="group" aria-label={guide.name}>
      <div className="row between">
        <div className="brand-title">
          {guide.brands.map((b) => (
            <BrandIcon key={b} name={b} />
          ))}
          <strong>{guide.name}</strong>
        </div>
        {status === "verbonden" ? (
          <span className="badge ok">Verbonden</span>
        ) : status === "ingesteld" ? (
          <span className="badge planned">Ingesteld</span>
        ) : (
          <span className="badge off">Niet verbonden</span>
        )}
      </div>
      <p className="muted">
        {guide.short}
        {account ? <span className="block">Account: {account}</span> : null}
      </p>
      {actions}
      {wizard}
    </div>
  );
}

/**
 * De vijf stappen. Stap 3 bevat de echte velden en knop (`children`); zodra de koppeling er is,
 * springt de wizard naar "Controleren".
 */
export function ConnectWizard({ guide, connected, account, onClose, onRecheck, children }: { guide: ConnectGuide; connected: boolean; account?: string; onClose: () => void; onRecheck: () => void; children: ReactNode }) {
  const { backend } = useApp();
  const [step, setStep] = useState(0);
  useEffect(() => {
    if (connected) setStep((s) => (s === 2 ? 3 : s));
  }, [connected]);
  const open = (url: string) => void backend.openLink(url).catch(() => undefined);
  return (
    <div className="connect-wizard" role="dialog" aria-label={`${guide.name} koppelen`}>
      <div className="row between">
        <b>
          Stap {step + 1} van {STEPS.length}: {STEPS[step]}
        </b>
        <button className="icon-btn small" onClick={onClose} aria-label="Wizard sluiten">
          <X size={16} aria-hidden />
        </button>
      </div>
      <ol className="connect-steps" aria-label="Stappen">
        {STEPS.map((s, i) => (
          <li key={s} className={i < step ? "done" : i === step ? "now" : ""} aria-current={i === step ? "step" : undefined}>
            <span aria-hidden>{i < step ? <Check size={13} /> : i + 1}</span> {s}
          </li>
        ))}
      </ol>
      {step === 0 && (
        <div className="stack">
          <ul className="connect-list">
            {guide.can.map((c) => (
              <li key={c}>{c}</li>
            ))}
          </ul>
          <p>
            <b>Hoe je koppelt:</b> {METHOD_TEXT[guide.method]}
          </p>
          <p className="muted">
            <b>Rechten:</b> {guide.rights.join(" · ")}
          </p>
        </div>
      )}
      {step === 1 && (
        <ol className="connect-list">
          {guide.prepare.map((p) => (
            <li key={p.text}>
              {p.text}
              {p.link && (
                <button className="link block" onClick={() => open(p.link!.url)}>
                  <ExternalLink size={13} aria-hidden /> {p.link.label}
                </button>
              )}
            </li>
          ))}
        </ol>
      )}
      {step === 2 && <div className="stack">{children}</div>}
      {step === 3 && (
        <div className="stack" role="status">
          {connected ? (
            <p className="ok-text">Verbonden{account ? ` als ${account}` : ""}. De verbinding werkt.</p>
          ) : (
            <p className="error-text">Nog niet verbonden. Ga terug naar stap 3 en probeer het opnieuw; de melding daar zegt wat er misging.</p>
          )}
          <div className="row">
            <button className="btn ghost small" onClick={onRecheck}>
              Opnieuw controleren
            </button>
          </div>
        </div>
      )}
      {step === 4 && (
        <div className="stack">
          <p className="ok-text">Klaar! {guide.next}</p>
          <p className="muted small-text">Ontkoppelen kan altijd op deze kaart; dan wist ARNET de sleutel uit de keyring.</p>
        </div>
      )}
      <div className="row">
        {step > 0 && (
          <button className="btn ghost" onClick={() => setStep(step - 1)}>
            Terug
          </button>
        )}
        {step < STEPS.length - 1 && step !== 2 && (
          <button className="btn primary" onClick={() => setStep(step + 1)} disabled={step === 3 && !connected}>
            Volgende
          </button>
        )}
        {step === 2 && connected && (
          <button className="btn primary" onClick={() => setStep(3)}>
            Volgende
          </button>
        )}
        {step === STEPS.length - 1 && (
          <button className="btn primary" onClick={onClose}>
            Sluiten
          </button>
        )}
      </div>
    </div>
  );
}
