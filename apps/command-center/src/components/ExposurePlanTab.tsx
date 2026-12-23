import { useCallback, useEffect, useState } from "react";
import { CheckCircle2, Pause, Play, Sparkles, Zap } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { ExposureCampaign, ExposurePlan, ExposurePlanDetail } from "../lib/types";

interface Props {
  campaign: ExposureCampaign | null;
  blocked: boolean;
  onNotify: (msg: { ok: boolean; text: string }) => void;
  onUpdated: () => void;
}

export function ExposurePlanTab({ campaign, blocked, onNotify, onUpdated }: Props) {
  const { backend } = useApp();
  const [plans, setPlans] = useState<ExposurePlan[]>([]);
  const [detail, setDetail] = useState<ExposurePlanDetail | null>(null);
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
        <p className="muted">Maak eerst een Exposure-campagne aan onder <b>Overzicht &amp; Campagnes</b> om een Groot Exposure-Plan op te stellen.</p>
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
      onNotify({ ok: true, text: `Groot Exposure-Plan (${days} dagen) opgesteld met ${created.steps.length} uitvoerbare stappen.` });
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

  return (
    <div className="stack">
      <div className="card stack">
        <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
          <div>
            <h3>Groot Exposure-Plan &amp; Zelfstandige Uitvoering</h3>
            <p className="muted small">
              ARNET Brain stelt een compleet plan op met leerpunten uit het groeigeheugen en voert het na jouw goedkeuring
              zelfstandig stap voor stap uit via <code>arnet-agentd</code> (externe posts en deals blijven altijd achter
              Goedkeuringen).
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

      {detail && (
        <>
          <div className="card stack">
            <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
              <div>
                <h3>{detail.plan.title}</h3>
                <span className={`sw-st ${detail.plan.status === "actief" || detail.plan.status === "afgerond" ? "ok" : "via"}`}>
                  {detail.plan.status}
                </span>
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
            <pre style={{ whiteSpace: "pre-wrap", fontSize: 13, margin: 0 }}>{detail.plan.summary_markdown}</pre>
          </div>

          <div className="card stack">
            <h3>Uitvoeringsstappen ({detail.steps.filter((s) => s.status === "klaar").length} / {detail.steps.length} klaar)</h3>
            <ul className="cm-list">
              {detail.steps.map((s) => (
                <li key={s.id} className="cm-item">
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
