import { useCallback, useEffect, useState } from "react";
import { CheckCircle2, ClipboardCopy, Flame, Pause, Play, Sparkles, Target, Zap } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents } from "../lib/format";
import type { ExposureCampaign, ExposurePlan, ExposurePlanDetail } from "../lib/types";

interface Props {
  campaign: ExposureCampaign | null;
  blocked: boolean;
  onNotify: (msg: { ok: boolean; text: string }) => void;
  onUpdated: () => void;
}

interface BudgetSlice {
  label: string;
  pct: number;
  cents: number;
}

export function ExposurePlanTab({ campaign, blocked, onNotify, onUpdated }: Props) {
  const { backend } = useApp();
  const [plans, setPlans] = useState<ExposurePlan[]>([]);
  const [detail, setDetail] = useState<ExposurePlanDetail | null>(null);
  const [showRaw, setShowRaw] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);

  const load = useCallback(
    async (preferId?: number) => {
      if (!campaign) {
        setPlans([]);
        setDetail(null);
        return;
      }
      try {
        const list = await backend.exposureListPlans(campaign.id);
        setPlans(list);
        const targetId = preferId ?? detail?.plan.id ?? list[0]?.id ?? null;
        if (targetId && list.some((p) => p.id === targetId)) {
          setDetail(await backend.exposureGetPlan(targetId));
        } else if (list[0]) {
          setDetail(await backend.exposureGetPlan(list[0].id));
        } else {
          setDetail(null);
        }
      } catch (e) {
        onNotify({ ok: false, text: errorText(e) });
      }
    },
    [backend, campaign, detail?.plan.id, onNotify],
  );

  useEffect(() => {
    void load();
  }, [campaign?.id]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!campaign) {
    return (
      <div className="card">
        <p className="muted">
          Maak eerst een Exposure-campagne aan onder <b>Overzicht &amp; Campagnes</b> om een Groot Exposure-Plan op te
          stellen.
        </p>
      </div>
    );
  }

  const handleGenerate = async (days: number) => {
    setBusy(`gen-${days}`);
    try {
      const created = await backend.exposureGeneratePlan(campaign.id, days);
      setDetail(created);
      await load(created.plan.id);
      onUpdated();
      const aiUsed = Boolean(created.plan.kpi_targets?.ai_generated);
      onNotify({
        ok: true,
        text: `Groot Exposure-Plan (${days} dagen) opgesteld met ${created.steps.length} uitvoerbare stappen (${aiUsed ? "met ARNET Brain AI" : "offline niche-strategie"}).`,
      });
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const handleApprove = async (planId: number) => {
    setBusy("approve");
    try {
      const updated = await backend.exposureApprovePlan(planId);
      setDetail(updated);
      await load(planId);
      onUpdated();
      onNotify({
        ok: true,
        text: "Exposure-plan goedgekeurd en geactiveerd! Alle stappen staan nu als echte taken klaar voor ARNET-uitvoering.",
      });
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const handleRunTick = async (planId: number) => {
    setBusy("tick");
    try {
      const res = await backend.exposureRunPlanTick(planId);
      await load(planId);
      onUpdated();
      onNotify({ ok: true, text: res.message });
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const copyHook = (hook: string) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(hook).then(() => onNotify({ ok: true, text: "Virale hook gekopieerd!" }));
    }
  };

  const kpis = (detail?.plan.kpi_targets ?? {}) as Record<string, unknown>;
  const aiGenerated = Boolean(kpis.ai_generated);
  const strategyCore = typeof kpis.strategie_kern === "string" ? kpis.strategie_kern : "";
  const painPoints = Array.isArray(kpis.pijnpunten) ? (kpis.pijnpunten as string[]) : [];
  const viralHooks = Array.isArray(kpis.virale_hooks) ? (kpis.virale_hooks as string[]) : [];
  const budgetSplit = Array.isArray(kpis.budget_verdeling) ? (kpis.budget_verdeling as BudgetSlice[]) : [];
  const targetClippers = typeof kpis.doel_gevonden_clippers === "number" ? kpis.doel_gevonden_clippers : 0;
  const targetPosts = typeof kpis.doel_eigen_posts === "number" ? kpis.doel_eigen_posts : 0;

  const doneSteps = detail ? detail.steps.filter((s) => s.status === "klaar").length : 0;
  const totalSteps = detail?.steps.length ?? 0;
  const progressPct = totalSteps > 0 ? Math.round((doneSteps / totalSteps) * 100) : 0;

  return (
    <div className="stack">
      <div className="card stack">
        <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
          <div style={{ flex: 1, minWidth: 240 }}>
            <h3>Groot Exposure-Plan &amp; Zelfstandige Uitvoering</h3>
            <p className="muted small">
              ARNET Brain stelt een compleet plan op met virale video-hooks, budgetverdeling en leerpunten uit je
              groeigeheugen. Na jouw goedkeuring voert <code>arnet-agentd</code> de stappen zelfstandig uit (externe
              posts en deals blijven altijd achter <b>Goedkeuringen</b>).
            </p>
          </div>
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <button className="btn small" disabled={blocked || busy !== null} onClick={() => void handleGenerate(14)}>
              <Sparkles size={14} aria-hidden /> {busy === "gen-14" ? "Maken…" : "14-dagen plan maken"}
            </button>
            <button className="btn primary small" disabled={blocked || busy !== null} onClick={() => void handleGenerate(30)}>
              <Sparkles size={14} aria-hidden /> {busy === "gen-30" ? "Maken…" : "30-dagen Groot Plan maken"}
            </button>
          </div>
        </div>

        {plans.length > 1 && (
          <div className="row" style={{ gap: 6, flexWrap: "wrap" }}>
            {plans.map((p) => (
              <button
                key={p.id}
                className={`btn small${detail?.plan.id === p.id ? " primary" : " ghost"}`}
                onClick={() => void load(p.id)}
              >
                {p.title} ({p.status})
              </button>
            ))}
          </div>
        )}
      </div>

      {!detail && (
        <div className="card">
          <p className="muted small">
            Nog geen Groot Exposure-Plan voor <b>{campaign.name}</b>. Klik rechtsboven op{" "}
            <b>30-dagen Groot Plan maken</b> om direct jouw strategie, virale hooks en week-voor-week stappenplan te
            genereren.
          </p>
        </div>
      )}

      {detail && (
        <>
          {/* Strategie & Besturing */}
          <div className="card stack">
            <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
              <div className="row" style={{ gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                <h3 style={{ margin: 0 }}>{detail.plan.title}</h3>
                <span className={`sw-st ${detail.plan.status === "actief" || detail.plan.status === "afgerond" ? "ok" : "via"}`}>
                  {detail.plan.status}
                </span>
                <span className="sw-st via">{aiGenerated ? "ARNET Brain AI" : "Offline strategie-sjabloon"}</span>
              </div>
              <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
                {detail.plan.status === "concept" && (
                  <button
                    className="btn primary"
                    disabled={blocked || busy !== null}
                    onClick={() => void handleApprove(detail.plan.id)}
                  >
                    <CheckCircle2 size={15} aria-hidden /> Plan goedkeuren &amp; uitvoeren
                  </button>
                )}
                {detail.plan.status === "actief" && (
                  <>
                    <button
                      className="btn primary small"
                      disabled={blocked || busy !== null}
                      onClick={() => void handleRunTick(detail.plan.id)}
                    >
                      <Zap size={14} aria-hidden /> {busy === "tick" ? "Uitvoeren…" : "Volgende stap nu uitvoeren"}
                    </button>
                    <button
                      className="btn ghost small"
                      disabled={blocked || busy !== null}
                      onClick={async () => {
                        setDetail(await backend.exposureSetPlanStatus(detail.plan.id, "gepauzeerd"));
                        onNotify({ ok: true, text: "Exposure-plan gepauzeerd." });
                      }}
                    >
                      <Pause size={14} aria-hidden /> Pauzeren
                    </button>
                  </>
                )}
                {detail.plan.status === "gepauzeerd" && (
                  <button
                    className="btn primary small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      setDetail(await backend.exposureSetPlanStatus(detail.plan.id, "actief"));
                      onNotify({ ok: true, text: "Exposure-plan hervat." });
                    }}
                  >
                    <Play size={14} aria-hidden /> Hervatten
                  </button>
                )}
              </div>
            </div>

            {strategyCore && (
              <p className="small" style={{ margin: 0 }}>
                <b>Kernstrategie:</b> {strategyCore}
              </p>
            )}

            {/* Streefdoelen & Voortgangsbalk */}
            <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(160px, 1fr))", gap: 10 }}>
              <div className="cm-item">
                <span className="muted small">Streefdoel clippers</span>
                <strong style={{ fontSize: 20, display: "block" }}>{targetClippers || "—"}</strong>
                <span className="muted small">te vinden accounts</span>
              </div>
              <div className="cm-item">
                <span className="muted small">Streefdoel eigen posts</span>
                <strong style={{ fontSize: 20, display: "block" }}>{targetPosts || "—"}</strong>
                <span className="muted small">in {detail.plan.horizon_days} dagen</span>
              </div>
              <div className="cm-item">
                <span className="muted small">Uitvoering voortgang</span>
                <strong style={{ fontSize: 20, display: "block" }}>
                  {doneSteps} / {totalSteps} ({progressPct}%)
                </strong>
                <div style={{ height: 6, borderRadius: 999, background: "rgba(255,255,255,0.08)", marginTop: 4, overflow: "hidden" }}>
                  <div style={{ width: `${progressPct}%`, height: "100%", background: "var(--act, #10b981)" }} />
                </div>
              </div>
            </div>

            {painPoints.length > 0 && (
              <div>
                <b className="small">
                  <Target size={14} aria-hidden /> Doelgroep-pijnpunten om op in te spelen:
                </b>
                <ul className="muted small" style={{ marginTop: 4, paddingLeft: 18 }}>
                  {painPoints.map((pt, i) => (
                    <li key={i}>{pt}</li>
                  ))}
                </ul>
              </div>
            )}

            {/* Budgetverdeling */}
            {budgetSplit.length > 0 && (
              <div className="stack" style={{ gap: 6 }}>
                <b className="small">Voorgestelde budgetverdeling ({formatCents(campaign.max_budget_cents)} plafond):</b>
                <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8 }}>
                  {budgetSplit.map((b, idx) => (
                    <div key={idx} className="cm-item">
                      <div className="row" style={{ justifyContent: "space-between" }}>
                        <span className="small">
                          <b>{b.pct}%</b>
                        </span>
                        <span className="small">{formatCents(b.cents)}</span>
                      </div>
                      <p className="muted small" style={{ margin: "4px 0 0" }}>
                        {b.label}
                      </p>
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div>
              <button className="btn ghost small" onClick={() => setShowRaw((v) => !v)}>
                {showRaw ? "Verberg volledige markdown-samenvatting" : "Toon volledige markdown-samenvatting"}
              </button>
              {showRaw && (
                <pre style={{ whiteSpace: "pre-wrap", fontSize: 12, marginTop: 8 }}>{detail.plan.summary_markdown}</pre>
              )}
            </div>
          </div>

          {/* Virale Video-Hooks kaarten */}
          {viralHooks.length > 0 && (
            <div className="card stack">
              <div className="row" style={{ alignItems: "center", gap: 8 }}>
                <Flame size={17} aria-hidden />
                <h3 style={{ margin: 0 }}>Virale Video-Hooks &amp; Openingszinnen</h3>
              </div>
              <p className="muted small">
                Gebruik deze openingszinnen in de eerste 3 seconden van je promo-clips of stuur ze mee aan je clippers.
              </p>
              <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))", gap: 8 }}>
                {viralHooks.map((hook, idx) => (
                  <div key={idx} className="cm-item stack" style={{ justifyContent: "space-between", gap: 6 }}>
                    <p className="small" style={{ margin: 0 }}>
                      <b>Hook #{idx + 1}:</b> &ldquo;{hook}&rdquo;
                    </p>
                    <div>
                      <button className="btn ghost small" onClick={() => copyHook(hook)}>
                        <ClipboardCopy size={13} aria-hidden /> Kopieer hook
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* Uitvoeringsstappen tijdlijn */}
          <div className="card stack">
            <h3>
              Uitvoeringsstappen ({doneSteps} / {totalSteps} klaar)
            </h3>
            <ul className="cm-list">
              {detail.steps.map((s) => (
                <li
                  key={s.id}
                  className="cm-item"
                  style={{
                    borderLeft:
                      s.status === "klaar"
                        ? "3px solid var(--act, #10b981)"
                        : s.status === "wacht_goedkeuring"
                          ? "3px solid #f59e0b"
                          : "3px solid rgba(255,255,255,0.15)",
                  }}
                >
                  <div className="cm-item-head">
                    <b>
                      Dag {s.day_number} · [{s.step_kind.toUpperCase()}] {s.title}
                    </b>
                    <span className={`sw-st ${s.status === "klaar" ? "ok" : s.status === "mislukt" ? "off" : "via"}`}>
                      {s.status}
                    </span>
                  </div>
                  <p className="muted small">{s.detail}</p>
                  {s.outcome && <p className="cm-ok small">{s.outcome}</p>}
                  {detail.plan.status === "actief" && s.status === "gepland" && (
                    <div style={{ marginTop: 4 }}>
                      <button
                        className="btn small"
                        disabled={blocked || busy !== null}
                        onClick={async () => {
                          setBusy(`step-${s.id}`);
                          try {
                            const done = await backend.exposureExecutePlanStep(s.id);
                            await load(detail.plan.id);
                            onUpdated();
                            onNotify({ ok: true, text: `Stap '${done.title}': ${done.outcome}` });
                          } catch (e) {
                            onNotify({ ok: false, text: errorText(e) });
                          } finally {
                            setBusy(null);
                          }
                        }}
                      >
                        <Play size={13} aria-hidden /> Deze stap uitvoeren
                      </button>
                    </div>
                  )}
                </li>
              ))}
            </ul>
          </div>
        </>
      )}
    </div>
  );
}
