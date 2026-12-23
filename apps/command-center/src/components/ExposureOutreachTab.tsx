import { useCallback, useEffect, useState } from "react";
import { BellRing, Calculator, CheckCircle2, ClipboardCopy, Edit3, ExternalLink, FileCheck2, Handshake, Save, Send, TrendingDown } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents } from "../lib/format";
import type {
  ExposureCampaign,
  ExposureClipVerification,
  ExposureDeal,
  ExposureDealCalcResult,
  ExposureDealModel,
  ExposureOutreach,
  ExposureProspect,
} from "../lib/types";

const DEAL_MODELS: { id: ExposureDealModel; label: string; short: string }[] = [
  { id: "cpm", label: "Pay-per-view / CPM (per 1.000 weergaven)", short: "CPM" },
  { id: "flat_fee", label: "Vaste prijs per plaatsing (Flat fee)", short: "Vaste prijs" },
  { id: "bundle", label: "Pakketdeal / Bundel (meerdere clips)", short: "Bundel" },
  { id: "affiliate", label: "Affiliate / Commissie per verkoop (CPA)", short: "Affiliate" },
  { id: "hybrid", label: "Hybride (vaste basis + CPM-bonus)", short: "Hybride" },
];

interface Props {
  campaign: ExposureCampaign | null;
  blocked: boolean;
  onNotify: (msg: { ok: boolean; text: string }) => void;
  onUpdated: () => void;
}

export function ExposureOutreachTab({ campaign, blocked, onNotify, onUpdated }: Props) {
  const { backend } = useApp();
  const [outreach, setOutreach] = useState<ExposureOutreach[]>([]);
  const [dueFollowups, setDueFollowups] = useState<ExposureOutreach[]>([]);
  const [todayCount, setTodayCount] = useState(0);
  const [prospects, setProspects] = useState<ExposureProspect[]>([]);
  const [deals, setDeals] = useState<ExposureDeal[]>([]);
  const [verifications, setVerifications] = useState<Record<number, ExposureClipVerification[]>>({});
  const [busy, setBusy] = useState<string | null>(null);

  // Inline bericht bewerken
  const [editId, setEditId] = useState<number | null>(null);
  const [editSubject, setEditSubject] = useState("");
  const [editBody, setEditBody] = useState("");

  // Reactie & tarief vastleggen
  const [replyOpenId, setReplyOpenId] = useState<number | null>(null);
  const [replyText, setReplyText] = useState("");
  const [replyRateEuro, setReplyRateEuro] = useState("");
  const [replyOptOut, setReplyOptOut] = useState(false);

  // Nieuwe deal aanmaken
  const [dealProspectId, setDealProspectId] = useState<string>("");
  const [dealModel, setDealModel] = useState<ExposureDealModel>("cpm");
  const [dealBaseEuro, setDealBaseEuro] = useState("0");
  const [dealCpmEuro, setDealCpmEuro] = useState("2.50");
  const [dealMinViews, setDealMinViews] = useState("5000");
  const [dealMaxEuro, setDealMaxEuro] = useState("200");
  const [dealCoupon, setDealCoupon] = useState("");

  // Clip-verificatie
  const [verifyDealId, setVerifyDealId] = useState<number | null>(null);
  const [verifyUrl, setVerifyUrl] = useState("");
  const [verifyUseYtdlp, setVerifyUseYtdlp] = useState(false);
  const [verifyManualViews, setVerifyManualViews] = useState("50000");

  // Deal & CPM calculator
  const [calcModel, setCalcModel] = useState<ExposureDealModel>("cpm");
  const [calcBaseEuro, setCalcBaseEuro] = useState("50");
  const [calcCpmEuro, setCalcCpmEuro] = useState("2.50");
  const [calcMinViews, setCalcMinViews] = useState("5000");
  const [calcMaxEuro, setCalcMaxEuro] = useState("250");
  const [calcClips, setCalcClips] = useState("10");
  const [calcCommissionPct, setCalcCommissionPct] = useState("15");
  const [calcViews, setCalcViews] = useState("50000");
  const [calcRevenueEuro, setCalcRevenueEuro] = useState("1000");
  const [calcResult, setCalcResult] = useState<ExposureDealCalcResult | null>(null);

  const toCents = (raw: string) => {
    const n = Number(raw.replace(",", "."));
    return Number.isFinite(n) && n >= 0 ? Math.round(n * 100) : 0;
  };

  const load = useCallback(async () => {
    if (!campaign) {
      setOutreach([]);
      setDueFollowups([]);
      setDeals([]);
      setProspects([]);
      return;
    }
    try {
      const [o, due, cnt, ps, ds] = await Promise.all([
        backend.exposureListOutreach(campaign.id),
        backend.exposureDueFollowups(campaign.id),
        backend.exposureOutreachTodayCount(campaign.id),
        backend.exposureListProspects(campaign.id),
        backend.exposureListDeals(campaign.id),
      ]);
      setOutreach(o);
      setDueFollowups(due);
      setTodayCount(cnt);
      setProspects(ps);
      setDeals(ds);
      if (!dealProspectId && ps[0]) setDealProspectId(String(ps[0].id));
      const vEntries = await Promise.all(ds.map(async (d) => [d.id, await backend.exposureListVerifications(d.id)] as const));
      setVerifications(Object.fromEntries(vEntries));
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    }
  }, [backend, campaign, dealProspectId, onNotify]);

  useEffect(() => {
    void load();
  }, [load]);

  const handleCalculateDeal = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("calc");
    try {
      setCalcResult(
        await backend.exposureCalculateDeal({
          deal_type: calcModel,
          base_fee_cents: toCents(calcBaseEuro),
          cpm_rate_cents: toCents(calcCpmEuro),
          min_views_threshold: Math.max(0, Math.round(Number(calcMinViews) || 0)),
          max_payout_cents: toCents(calcMaxEuro),
          bundle_clip_count: Math.max(1, Math.round(Number(calcClips) || 1)),
          commission_pct: Number(calcCommissionPct.replace(",", ".")) || 0,
          measured_views: Math.max(0, Math.round(Number(calcViews) || 0)),
          attributed_revenue_cents: toCents(calcRevenueEuro),
        }),
      );
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleCreateDeal = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!campaign || !dealProspectId) return;
    setBusy("deal");
    try {
      await backend.exposureCreateDeal(campaign.id, {
        prospect_id: Number(dealProspectId),
        deal_type: dealModel,
        base_fee_cents: toCents(dealBaseEuro),
        cpm_rate_cents: toCents(dealCpmEuro),
        min_views_threshold: Math.max(0, Math.round(Number(dealMinViews) || 0)),
        max_payout_cents: toCents(dealMaxEuro),
        coupon_code: dealCoupon,
      });
      setDealCoupon("");
      await load();
      onUpdated();
      onNotify({ ok: true, text: "Clipper-deal aangemaakt met unieke UTM-link. Vraag goedkeuring aan voordat er geld wordt toegezegd." });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleVerifyClip = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!verifyDealId) return;
    setBusy(`verify-${verifyDealId}`);
    try {
      const res = await backend.exposureVerifyClip(verifyDealId, {
        clip_url: verifyUrl,
        use_ytdlp: verifyUseYtdlp,
        manual_is_live: true,
        manual_has_link: true,
        manual_views: verifyUseYtdlp ? null : Math.max(0, Math.round(Number(verifyManualViews) || 0)),
      });
      setVerifyUrl("");
      setVerifyDealId(null);
      await load();
      onUpdated();
      onNotify({
        ok: true,
        text: `Clip geverifieerd: berekende uitbetaling ${formatCents(res.calculated_payout_cents)} (${res.notes})`,
      });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleCopyAndOpen = (o: ExposureOutreach) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(o.body);
    }
    const p = prospects.find((x) => x.id === o.prospect_id);
    if (p?.profile_url) {
      void backend.openLink(p.profile_url);
      onNotify({ ok: true, text: `Bericht voor ${o.prospect_handle} gekopieerd en profiel geopend.` });
    } else {
      onNotify({ ok: true, text: `Bericht voor ${o.prospect_handle} gekopieerd naar klembord.` });
    }
  };

  // Tarievenvergelijker (alle ontvangen tarieven gerangschikt op verwachte eCPM / prijs)
  const quotedRates = outreach
    .filter((o) => o.asked_rate_cents !== null && o.asked_rate_cents > 0)
    .map((o) => {
      const p = prospects.find((x) => x.id === o.prospect_id);
      const rate = o.asked_rate_cents ?? 0;
      const avgViews = p?.avg_views ?? null;
      const estEcpm = avgViews && avgViews > 0 ? Math.round((rate * 1000) / avgViews) : null;
      return { o, p, rate, avgViews, estEcpm };
    })
    .sort((a, b) => (a.estEcpm ?? a.rate) - (b.estEcpm ?? b.rate));

  return (
    <div className="stack">
      {/* 0. Follow-up Radar (alleen zichtbaar als er verstreken follow-ups klaarstaan) */}
      {campaign && dueFollowups.length > 0 && (
        <div className="card stack" style={{ borderLeft: "3px solid #f59e0b" }}>
          <div className="row" style={{ alignItems: "center", gap: 8 }}>
            <BellRing size={17} aria-hidden />
            <h3 style={{ margin: 0 }}>Follow-up Radar ({dueFollowups.length} opvolging(en) klaar)</h3>
          </div>
          <p className="muted small">
            Deze clippers/accounts hebben na de ingestelde wachttijd nog niet gereageerd. Zet met 1 klik een beleefde
            herinnering klaar als concept.
          </p>
          <ul className="cm-list">
            {dueFollowups.map((f) => (
              <li key={f.id} className="cm-item">
                <div className="cm-item-head">
                  <b>
                    {f.prospect_handle} ({f.prospect_platform} · via {f.channel})
                  </b>
                  <button
                    className="btn primary small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      setBusy(`fu-${f.id}`);
                      try {
                        await backend.exposureCreateFollowupDraft(f.id);
                        await load();
                        onUpdated();
                        onNotify({ ok: true, text: `Beleefd opvolg-concept voor ${f.prospect_handle} klaargezet.` });
                      } catch (e) {
                        onNotify({ ok: false, text: errorText(e) });
                      } finally {
                        setBusy(null);
                      }
                    }}
                  >
                    Opvolg-concept klaarzetten
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}

      {/* 1. Outreach wachtrij & tariefaanvragen */}
      {campaign && (
        <div className="card stack">
          <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
            <div>
              <h3>Stap 3 · Outreach &amp; Tariefaanvragen</h3>
              <p className="muted small">
                Vandaag aangevraagd/verzonden: <b>{todayCount} / 20</b> (anti-spam daglimiet). Pas elk conceptbericht
                direct aan, bied aan bij <b>Goedkeuringen</b> en leg daarna ontvangen tarieven vast.
              </p>
            </div>
          </div>

          {outreach.length === 0 ? (
            <p className="muted small">
              Nog geen berichten. Ga naar <b>Clippers &amp; Accounts</b> en klik op <b>Maak tariefaanvragen</b>.
            </p>
          ) : (
            <ul className="cm-list">
              {outreach.map((o) => (
                <li key={o.id} className="cm-item">
                  <div className="cm-item-head">
                    <b>
                      {o.prospect_handle} ({o.prospect_platform} · via {o.channel})
                    </b>
                    <span className={`sw-st ${o.status === "reactie" || o.status === "verzonden" ? "ok" : "via"}`}>
                      {o.status}
                    </span>
                  </div>

                  {editId === o.id ? (
                    <div className="stack" style={{ marginTop: 8 }}>
                      <input value={editSubject} onChange={(e) => setEditSubject(e.target.value)} placeholder="Onderwerp" />
                      <textarea rows={5} value={editBody} onChange={(e) => setEditBody(e.target.value)} />
                      <div className="row" style={{ gap: 6 }}>
                        <button
                          className="btn primary small"
                          disabled={busy !== null}
                          onClick={async () => {
                            setBusy(`edit-o-${o.id}`);
                            try {
                              await backend.exposureUpdateOutreachDraft(o.id, editSubject, editBody);
                              setEditId(null);
                              await load();
                              onNotify({ ok: true, text: `Conceptbericht voor ${o.prospect_handle} opgeslagen.` });
                            } catch (e) {
                              onNotify({ ok: false, text: errorText(e) });
                            } finally {
                              setBusy(null);
                            }
                          }}
                        >
                          <Save size={13} aria-hidden /> Wijzigingen opslaan
                        </button>
                        <button className="btn ghost small" onClick={() => setEditId(null)}>
                          Annuleren
                        </button>
                      </div>
                    </div>
                  ) : (
                    <>
                      <p className="small">
                        <b>{o.subject}</b>
                      </p>
                      <p className="muted small" style={{ whiteSpace: "pre-wrap" }}>
                        {o.body}
                      </p>
                    </>
                  )}

                  {o.reply_text && (
                    <p className="cm-ok small">
                      Reactie: &ldquo;{o.reply_text}&rdquo;
                      {o.asked_rate_cents !== null && ` · Gevraagd tarief: ${formatCents(o.asked_rate_cents)}`}
                    </p>
                  )}

                  <div className="row" style={{ gap: 6, flexWrap: "wrap", marginTop: 6 }}>
                    {o.status === "concept" && editId !== o.id && (
                      <button
                        className="btn ghost small"
                        disabled={blocked || busy !== null}
                        onClick={() => {
                          setEditId(o.id);
                          setEditSubject(o.subject);
                          setEditBody(o.body);
                        }}
                      >
                        <Edit3 size={13} aria-hidden /> Bewerken
                      </button>
                    )}
                    {o.status === "concept" && (
                      <button
                        className="btn primary small"
                        disabled={blocked || busy !== null}
                        onClick={async () => {
                          setBusy(`prop-${o.id}`);
                          try {
                            await backend.exposureProposeOutreachSend(o.id, 20);
                            await load();
                            onUpdated();
                            onNotify({ ok: true, text: `Bericht aan ${o.prospect_handle} aangeboden bij Goedkeuringen.` });
                          } catch (e) {
                            onNotify({ ok: false, text: errorText(e) });
                          } finally {
                            setBusy(null);
                          }
                        }}
                      >
                        <Send size={13} aria-hidden /> Aanbieden ter goedkeuring
                      </button>
                    )}
                    <button className="btn ghost small" onClick={() => handleCopyAndOpen(o)}>
                      <ClipboardCopy size={13} aria-hidden /> Kopieer &amp; open profiel <ExternalLink size={12} aria-hidden />
                    </button>
                    {o.status === "wacht_goedkeuring" && (
                      <button
                        className="btn small"
                        disabled={blocked || busy !== null}
                        onClick={async () => {
                          setBusy(`sent-${o.id}`);
                          try {
                            await backend.exposureMarkOutreachSent(o.id);
                            await load();
                            onUpdated();
                            onNotify({ ok: true, text: `Gemarkeerd als verzonden; follow-up gepland over ${o.follow_up_after_days} dagen.` });
                          } catch (e) {
                            onNotify({ ok: false, text: errorText(e) });
                          } finally {
                            setBusy(null);
                          }
                        }}
                      >
                        <CheckCircle2 size={13} aria-hidden /> Markeer als verzonden
                      </button>
                    )}
                    {(o.status === "verzonden" || o.status === "wacht_goedkeuring") && (
                      <button
                        className="btn ghost small"
                        disabled={blocked}
                        onClick={() => {
                          setReplyOpenId(replyOpenId === o.id ? null : o.id);
                          setReplyText("");
                          setReplyRateEuro("");
                          setReplyOptOut(false);
                        }}
                      >
                        Reactie / tarief vastleggen
                      </button>
                    )}
                  </div>

                  {replyOpenId === o.id && (
                    <div className="row" style={{ gap: 8, flexWrap: "wrap", marginTop: 8 }}>
                      <input
                        style={{ flex: 1, minWidth: 200 }}
                        value={replyText}
                        onChange={(e) => setReplyText(e.target.value)}
                        placeholder="Antwoord van clipper/account (bijv. €150 per video)"
                      />
                      <input
                        style={{ width: 120 }}
                        value={replyRateEuro}
                        onChange={(e) => setReplyRateEuro(e.target.value)}
                        placeholder="Tarief (€)"
                      />
                      <label className="row small" style={{ gap: 4, alignItems: "center" }}>
                        <input type="checkbox" checked={replyOptOut} onChange={(e) => setReplyOptOut(e.target.checked)} />
                        Opt-out
                      </label>
                      <button
                        className="btn primary small"
                        onClick={async () => {
                          try {
                            await backend.exposureRecordOutreachReply(o.id, {
                              reply_text: replyText || (replyOptOut ? "Geen interesse (opt-out)" : "Reactie ontvangen"),
                              asked_rate_cents: replyRateEuro.trim() ? toCents(replyRateEuro) : null,
                              opt_out: replyOptOut,
                            });
                            setReplyOpenId(null);
                            await load();
                            onUpdated();
                            onNotify({ ok: true, text: "Reactie en tarief opgeslagen." });
                          } catch (e) {
                            onNotify({ ok: false, text: errorText(e) });
                          }
                        }}
                      >
                        Opslaan
                      </button>
                    </div>
                  )}
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {/* 1b. Tarievenvergelijker (eCPM-overzicht) zodra tarieven binnen zijn */}
      {campaign && quotedRates.length > 0 && (
        <div className="card stack">
          <div className="row" style={{ alignItems: "center", gap: 8 }}>
            <TrendingDown size={17} aria-hidden />
            <h3 style={{ margin: 0 }}>Tarievenvergelijker (beste eCPM eerst)</h3>
          </div>
          <p className="muted small">
            Vergelijk direct wat clippers vragen tegenover hun gemiddelde bereik, zodat je alleen de beste deals sluit.
          </p>
          <ul className="cm-list">
            {quotedRates.map(({ o, rate, avgViews, estEcpm }) => (
              <li key={o.id} className="cm-item">
                <div className="cm-item-head">
                  <b>
                    {o.prospect_handle} ({o.prospect_platform})
                  </b>
                  <span className="sw-st ok">
                    Gevraagd: {formatCents(rate)}
                    {estEcpm !== null ? ` · geschatte eCPM ${formatCents(estEcpm)}/1k` : ""}
                  </span>
                </div>
                <p className="muted small">
                  Gem. views: {avgViews ? avgViews.toLocaleString("nl-NL") : "onbekend"} · Reactie: &ldquo;{o.reply_text}&rdquo;
                </p>
              </li>
            ))}
          </ul>
        </div>
      )}

      {/* 2. Clipper-deals & Live Clip-Verificatie */}
      {campaign && (
        <div className="card stack">
          <div className="row" style={{ alignItems: "center", gap: 8 }}>
            <Handshake size={18} aria-hidden />
            <h3>Clipper-deals &amp; Live Clip-Verificatie</h3>
          </div>
          {prospects.length > 0 && (
            <form onSubmit={handleCreateDeal} className="stack">
              <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(170px, 1fr))", gap: 8 }}>
                <select value={dealProspectId} onChange={(e) => setDealProspectId(e.target.value)} aria-label="Kies clipper voor deal">
                  {prospects
                    .filter((p) => p.status !== "opt_out")
                    .map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.handle} ({p.platform})
                      </option>
                    ))}
                </select>
                <select value={dealModel} onChange={(e) => setDealModel(e.target.value as ExposureDealModel)}>
                  {DEAL_MODELS.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.short}
                    </option>
                  ))}
                </select>
                <input value={dealBaseEuro} onChange={(e) => setDealBaseEuro(e.target.value)} placeholder="Vaste basis (€)" />
                <input value={dealCpmEuro} onChange={(e) => setDealCpmEuro(e.target.value)} placeholder="CPM / 1k views (€)" />
                <input value={dealMinViews} onChange={(e) => setDealMinViews(e.target.value)} placeholder="Min. views" />
                <input value={dealMaxEuro} onChange={(e) => setDealMaxEuro(e.target.value)} placeholder="Max. cap (€)" />
                <input value={dealCoupon} onChange={(e) => setDealCoupon(e.target.value)} placeholder="Optionele code" />
              </div>
              <div>
                <button type="submit" className="btn primary small" disabled={blocked || busy === "deal"}>
                  Deal aanmaken
                </button>
              </div>
            </form>
          )}

          {deals.length > 0 && (
            <ul className="cm-list">
              {deals.map((d) => (
                <li key={d.id} className="cm-item">
                  <div className="cm-item-head">
                    <b>
                      Deal #{d.id}: {d.prospect_handle} ({d.deal_type})
                    </b>
                    <span className={`sw-st ${d.status === "geverifieerd" || d.status === "actief" ? "ok" : "via"}`}>
                      {d.status}
                    </span>
                  </div>
                  <p className="muted small">
                    Basis: {formatCents(d.base_fee_cents)} · CPM: {formatCents(d.cpm_rate_cents)}/1k · Min. views:{" "}
                    {d.min_views_threshold.toLocaleString("nl-NL")} · Harde cap: <b>{formatCents(d.max_payout_cents)}</b>
                    {d.tracking_utm_url && (
                      <>
                        {" "}
                        · UTM: <code>{d.tracking_utm_url}</code>
                      </>
                    )}
                  </p>
                  <div className="row" style={{ gap: 6, flexWrap: "wrap", marginTop: 4 }}>
                    {d.status === "voorstel" && (
                      <button
                        className="btn small"
                        disabled={blocked || busy !== null}
                        onClick={async () => {
                          await backend.exposureProposeDealApproval(d.id);
                          await load();
                          onUpdated();
                          onNotify({ ok: true, text: `Deal #${d.id} ter financiële goedkeuring aangeboden.` });
                        }}
                      >
                        Goedkeuring aanvragen
                      </button>
                    )}
                    <button
                      className="btn primary small"
                      disabled={blocked}
                      onClick={() => setVerifyDealId(verifyDealId === d.id ? null : d.id)}
                    >
                      <FileCheck2 size={13} aria-hidden /> Clip verifiëren
                    </button>
                  </div>

                  {verifyDealId === d.id && (
                    <form onSubmit={handleVerifyClip} className="row" style={{ gap: 8, flexWrap: "wrap", marginTop: 8 }}>
                      <input
                        required
                        style={{ flex: 1, minWidth: 220 }}
                        value={verifyUrl}
                        onChange={(e) => setVerifyUrl(e.target.value)}
                        placeholder="https://www.tiktok.com/@clipper/video/..."
                      />
                      <label className="row small" style={{ gap: 4, alignItems: "center" }}>
                        <input
                          type="checkbox"
                          checked={verifyUseYtdlp}
                          onChange={(e) => setVerifyUseYtdlp(e.target.checked)}
                        />
                        Live via yt-dlp
                      </label>
                      {!verifyUseYtdlp && (
                        <input
                          style={{ width: 130 }}
                          value={verifyManualViews}
                          onChange={(e) => setVerifyManualViews(e.target.value)}
                          placeholder="Gemeten views"
                        />
                      )}
                      <button type="submit" className="btn primary small" disabled={busy === `verify-${d.id}`}>
                        Controleer &amp; bereken
                      </button>
                    </form>
                  )}

                  {(verifications[d.id] ?? []).map((v) => (
                    <p key={v.id} className="cm-ok small" style={{ marginTop: 6 }}>
                      Geverifieerd: <code>{v.clip_url}</code> · Views:{" "}
                      {v.measured_views !== null ? v.measured_views.toLocaleString("nl-NL") : "onbekend"} · Uitbetaling:{" "}
                      <b>{formatCents(v.calculated_payout_cents)}</b>
                    </p>
                  ))}
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {/* 3. Deal- & CPM-Calculator */}
      <div className="card stack">
        <div className="row" style={{ alignItems: "center", gap: 8 }}>
          <Calculator size={18} aria-hidden />
          <h3>Clipper Deal- &amp; CPM-Calculator</h3>
        </div>
        <p className="muted small">
          Reken direct uit wat een clipper-deal kost met harde uitbetalingsgrens (cap) en minimale weergavendrempel —
          voor Pay-per-view/CPM, vaste prijs, bundels, affiliate en hybride deals.
        </p>
        <form onSubmit={handleCalculateDeal} className="stack">
          <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 10 }}>
            <label className="stack">
              <span className="small">Dealmodel</span>
              <select value={calcModel} onChange={(e) => setCalcModel(e.target.value as ExposureDealModel)}>
                {DEAL_MODELS.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.short} — {m.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="stack">
              <span className="small">Vaste basis / bundelprijs (€)</span>
              <input value={calcBaseEuro} onChange={(e) => setCalcBaseEuro(e.target.value)} />
            </label>
            <label className="stack">
              <span className="small">CPM per 1.000 views (€)</span>
              <input value={calcCpmEuro} onChange={(e) => setCalcCpmEuro(e.target.value)} />
            </label>
            <label className="stack">
              <span className="small">Minimale views-drempel</span>
              <input value={calcMinViews} onChange={(e) => setCalcMinViews(e.target.value)} />
            </label>
            <label className="stack">
              <span className="small">Max. uitbetaling / cap (€)</span>
              <input value={calcMaxEuro} onChange={(e) => setCalcMaxEuro(e.target.value)} />
            </label>
            <label className="stack">
              <span className="small">Gemeten echte views</span>
              <input value={calcViews} onChange={(e) => setCalcViews(e.target.value)} />
            </label>
            {calcModel === "bundle" && (
              <label className="stack">
                <span className="small">Aantal clips in bundel</span>
                <input value={calcClips} onChange={(e) => setCalcClips(e.target.value)} />
              </label>
            )}
            {calcModel === "affiliate" && (
              <>
                <label className="stack">
                  <span className="small">Commissie (%)</span>
                  <input value={calcCommissionPct} onChange={(e) => setCalcCommissionPct(e.target.value)} />
                </label>
                <label className="stack">
                  <span className="small">Gemeten omzet (€)</span>
                  <input value={calcRevenueEuro} onChange={(e) => setCalcRevenueEuro(e.target.value)} />
                </label>
              </>
            )}
          </div>
          <div>
            <button type="submit" className="btn primary small" disabled={busy === "calc"}>
              Uitbetaling berekenen
            </button>
          </div>
        </form>
        {calcResult && (
          <div className="cm-ok" role="status">
            <strong>Uitbetaling: {formatCents(calcResult.payout_cents)}</strong> — {calcResult.summary}
            {calcResult.effective_cpm_cents !== null && (
              <span> (Effectieve CPM: {formatCents(calcResult.effective_cpm_cents)} / 1.000 views)</span>
            )}
          </div>
        )}
      </div>
    </div>
  );
}
