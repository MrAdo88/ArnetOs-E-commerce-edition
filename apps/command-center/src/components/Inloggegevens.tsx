import { useEffect, useState } from "react";
import { KeyRound, Save, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { Inlog, NieuweInlog } from "../lib/types";

const LEEG: NieuweInlog = { naam: "", herkenning: "", gebruikersnaam: "", wachtwoord: "", code: "" };

/** B545: logins waarmee ARIA en haar agents zelf inloggen, op elke website of in elk programma. ARNET typt het
 * wachtwoord en de code van de authenticator zelf; ze gaan alleen de sleutelkluis van de computer in en komen nooit
 * terug in dit scherm, in de chat of bij een AI-model. */
export function InloggegevensCard() {
  const { backend } = useApp();
  const [lijst, setLijst] = useState<Inlog[]>([]);
  const [form, setForm] = useState<NieuweInlog>(LEEG);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);

  useEffect(() => {
    backend.inlogLijst().then(setLijst).catch((e) => setNote({ ok: false, text: errorText(e) }));
  }, [backend]);

  const zet = (k: keyof NieuweInlog, v: string | boolean) => setForm((f) => ({ ...f, [k]: v }));
  const bewerk = (i: Inlog) => {
    setForm({ id: i.id, naam: i.naam, herkenning: i.herkenning.join(", "), gebruikersnaam: i.gebruikersnaam, wachtwoord: "", code: "" });
    setNote(null);
  };
  const opslaan = async () => {
    setBusy(true);
    setNote(null);
    try {
      const i = await backend.inlogOpslaan({ ...form, wachtwoord: form.wachtwoord || undefined, code: form.code?.trim() || undefined });
      setLijst(await backend.inlogLijst());
      setForm(LEEG);
      setNote({ ok: true, text: `Login "${i.naam}" is opgeslagen. ARIA logt hier voortaan zelf mee in.` });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const weg = async (i: Inlog) => {
    setBusy(true);
    setNote(null);
    try {
      await backend.inlogVerwijderen(i.id);
      setLijst(await backend.inlogLijst());
      if (form.id === i.id) setForm(LEEG);
      setNote({ ok: true, text: `Login "${i.naam}" is verwijderd, met wachtwoord en code.` });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card stack" role="region" aria-label="Inloggegevens">
      <h3>
        <KeyRound size={18} aria-hidden /> Inloggegevens
      </h3>
      <p>
        Sla hier een login op voor elke website of elk programma waar ARIA zelf moet kunnen inloggen. Vraagt een site om in te loggen, dan typt ARNET de gebruikersnaam, het wachtwoord
        en de code van je authenticator-app zelf in. Het wachtwoord en de authenticatorsleutel gaan alleen de sleutelkluis van deze computer in: ARIA, de agents en het AI-model zien ze
        nooit, en ze komen niet terug in dit scherm. Geef nooit een wachtwoord in de chat.
      </p>
      <p className="muted">
        ARNET herkent de site aan de titel van het venster. Kies dus woorden die echt bij de site horen (bijvoorbeeld &quot;shopify&quot; of &quot;partnerplatform, bol.com&quot;), en log
        niet in via links uit onbekende mails. Bank- en betaalvensters bedient een agent nooit, ook niet met een login.
      </p>
      {lijst.length > 0 && (
        <ul className="stack" aria-label="Opgeslagen logins">
          {lijst.map((i) => (
            <li key={i.id} className="row">
              <span>
                <b>{i.naam}</b> · {i.gebruikersnaam} · herkend aan {i.herkenning.join(", ")}
                {i.heeft_code ? " · met authenticatorcode" : ""}
              </span>
              <button type="button" disabled={busy} onClick={() => bewerk(i)}>
                Wijzigen
              </button>
              <button type="button" disabled={busy} onClick={() => void weg(i)} aria-label={`Login ${i.naam} verwijderen`}>
                <Trash2 size={14} aria-hidden /> Verwijderen
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="stack" role="group" aria-label={form.id ? "Login wijzigen" : "Nieuwe login"}>
        <label>
          Naam
          <input value={form.naam} onChange={(e) => zet("naam", e.target.value)} placeholder="Shopify" />
        </label>
        <label>
          Herkenningswoorden (in de titel van het venster)
          <input value={form.herkenning} onChange={(e) => zet("herkenning", e.target.value)} placeholder="shopify" />
        </label>
        <label>
          Gebruikersnaam of e-mailadres
          <input value={form.gebruikersnaam} onChange={(e) => zet("gebruikersnaam", e.target.value)} autoComplete="off" />
        </label>
        <label>
          Wachtwoord{form.id ? " (leeg laten = ongewijzigd)" : ""}
          <input type="password" value={form.wachtwoord ?? ""} onChange={(e) => zet("wachtwoord", e.target.value)} autoComplete="new-password" />
        </label>
        <label>
          Authenticatorsleutel (optioneel; de sleutel die de site toont bij &quot;kan je de QR-code niet scannen?&quot;)
          <input type="password" value={form.code ?? ""} onChange={(e) => zet("code", e.target.value)} autoComplete="off" />
        </label>
        {form.id && lijst.find((i) => i.id === form.id)?.heeft_code && (
          <label className="row">
            <input type="checkbox" checked={!!form.code_wissen} onChange={(e) => zet("code_wissen", e.target.checked)} />
            Authenticatorsleutel verwijderen
          </label>
        )}
        <div className="row">
          <button type="button" className="primary" disabled={busy} onClick={() => void opslaan()}>
            <Save size={14} aria-hidden /> {form.id ? "Wijziging opslaan" : "Login opslaan"}
          </button>
          {form.id && (
            <button type="button" disabled={busy} onClick={() => setForm(LEEG)}>
              Annuleren
            </button>
          )}
        </div>
      </div>
      {note && (
        <p className={note.ok ? "ok" : "error"} role="status">
          {note.text}
        </p>
      )}
    </section>
  );
}
