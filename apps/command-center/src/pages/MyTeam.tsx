import { useCallback, useEffect, useState } from "react";
import { Archive, Copy, Pause, Pencil, Play, Plus, ShieldCheck, WandSparkles } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { useT, type Key } from "../i18n";
import type { Agent, AgentProfile, OpenWork, TeamTemplate } from "../lib/types";
import { AgentAvatar } from "../components/AgentAvatar";
import { AvatarPicker } from "../components/AvatarPicker";
import { AvatarStudio } from "../components/AvatarStudio";
import { AvatarPortrait } from "../components/AvatarPortrait";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { useAgentText } from "./Onboarding";

// Mijn team (B100, teams fase E): agents toevoegen (een rol mag vaker), aanpassen, dupliceren,
// pauzeren en archiveren. Bij pauzeren of archiveren met lopend werk (taken, werkstromen,
// automatiseringen) kies je eerst aan wie het gaat: nooit verweesd werk. Een profiel geeft nooit
// rechten of budget; die staan bij Agents (per agent).

const profileOf = (a: Agent): AgentProfile => ({ name: a.name, specialism: a.specialism, purpose: a.purpose, avatar: a.avatar, color: a.color, language: a.language, style: a.style });

function Member({ a, team, templates, onDone }: { a: Agent; team: Agent[]; templates: TeamTemplate[]; onDone: () => void }) {
  const { backend, navigate, weergave, setWeergave } = useApp();
  const { t, tErr } = useT();
  const agentText = useAgentText();
  const [edit, setEdit] = useState<AgentProfile | null>(null);
  const [pickAvatar, setPickAvatar] = useState(false);
  const [studio, setStudio] = useState(false);
  const [pending, setPending] = useState<{ status: "gepauzeerd" | "gearchiveerd"; work: OpenWork } | null>(null);
  const [to, setTo] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const tpl = a.template_id || a.id;
  const roleName = agentText(tpl, "name", templates.find((x) => x.id === tpl)?.name ?? a.role);

  const act = async (f: () => Promise<unknown>) => {
    setError(null);
    setSaved(false);
    try {
      await f();
      onDone();
    } catch (e) {
      setError(tErr(errorText(e)));
    }
  };

  const changeStatus = (status: "gepauzeerd" | "gearchiveerd") =>
    act(async () => {
      const open = await backend.teamOpenWork(a.id);
      // Automatiseringen gaan alleen mee bij archiveren; gepauzeerd blijven ze zichtbaar geblokkeerd.
      const work = status === "gearchiveerd" ? open : { ...open, automations: 0 };
      if (work.tasks + work.work + work.automations > 0) {
        setPending({ status, work });
        return;
      }
      await backend.teamSetStatus(a.id, status, null);
    });

  const others = team.filter((x) => x.id !== a.id && x.status === "actief");
  const actionWord = (s: "gepauzeerd" | "gearchiveerd") => t(s === "gepauzeerd" ? "team.pause" : "team.archive").toLowerCase();

  return (
    <li className="card team-member" aria-label={a.name} style={a.color ? { borderInlineStartColor: a.color } : undefined}>
      <div className="row">
        <AgentAvatar agentId={tpl} avatarId={a.avatar} size={128} />
        <div className="stack" style={{ gap: 2, flex: 1 }}>
          <b>{a.name}</b>
          <span className="small-text muted">
            {t("team.template", { role: roleName })}
            {a.specialism ? ` · ${a.specialism}` : ""}
            {a.personal ? ` · ${t("team.personal")}` : ""}
          </span>
          {a.purpose && <span className="small-text">{a.purpose}</span>}
        </div>
        <span className={`badge ${a.status === "actief" ? "ok" : a.status === "gepauzeerd" ? "planned" : "off"}`}>
          {t(a.status === "actief" ? "team.active" : a.status === "gepauzeerd" ? "team.paused" : "team.archived")}
        </span>
      </div>
      {edit ? (
        <div className="stack">
          <label className="field">
            <span>{t("wiz.team.name")}</span>
            <input aria-label={`${t("wiz.team.name")} ${a.id}`} value={edit.name} maxLength={40} onChange={(e) => setEdit({ ...edit, name: e.target.value })} />
          </label>
          <label className="field">
            <span>{t("wiz.team.specialism")}</span>
            <input aria-label={`${t("wiz.team.specialism")} ${a.id}`} value={edit.specialism} maxLength={80} onChange={(e) => setEdit({ ...edit, specialism: e.target.value })} />
          </label>
          <label className="field">
            <span>{t("wiz.team.purpose")}</span>
            <textarea aria-label={`${t("wiz.team.purpose")} ${a.id}`} rows={2} value={edit.purpose} maxLength={1000} onChange={(e) => setEdit({ ...edit, purpose: e.target.value })} />
          </label>
          <div className="row">
            <label className="field">
              <span>{t("wiz.team.style")}</span>
              <select value={edit.style} onChange={(e) => setEdit({ ...edit, style: e.target.value as AgentProfile["style"] })}>
                {(["", "zakelijk", "vriendelijk", "kort"] as const).map((x) => (
                  <option key={x} value={x}>
                    {t(`style.${x}` as Key)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>{t("wiz.team.language")}</span>
              <select value={edit.language} onChange={(e) => setEdit({ ...edit, language: e.target.value as AgentProfile["language"] })}>
                <option value="">{t("wiz.team.langFollow")}</option>
                <option value="nl">{t("lang.nl")}</option>
                <option value="en">{t("lang.en")}</option>
                <option value="ar">{t("lang.ar")}</option>
              </select>
            </label>
            <label className="field">
              <span>{t("wiz.team.color")}</span>
              <input type="color" value={edit.color || "#6366f1"} onChange={(e) => setEdit({ ...edit, color: e.target.value })} />
            </label>
          </div>
          <div className="row">
            <button className="btn ghost" onClick={() => setPickAvatar(true)}>Kies avatar</button>
            <span className="small-text muted">{getAvatarPreset(edit.avatar)?.name ?? "Standaardportret"}</span>
            {getAvatarPreset(edit.avatar) && <AvatarPortrait avatarId={edit.avatar} size={40} custom={weergave.avatar_custom?.[a.id]} />}
            {getAvatarPreset(edit.avatar) && <button className="btn ghost" onClick={() => setStudio(true)}>Uiterlijk aanpassen</button>}
          </div>
          {studio && getAvatarPreset(edit.avatar) && (
            <AvatarStudio
              avatarId={edit.avatar}
              name={edit.name || a.id}
              value={weergave.avatar_custom?.[a.id]}
              onCancel={() => setStudio(false)}
              onSave={(c) => {
                const all = { ...(weergave.avatar_custom ?? {}) };
                if (c) all[a.id] = c;
                else delete all[a.id];
                setWeergave({ avatar_custom: all });
                setStudio(false);
              }}
            />
          )}
          {pickAvatar && <AvatarPicker value={edit.avatar} onChoose={(id) => { setEdit({ ...edit, avatar: id }); setPickAvatar(false); }} onCancel={() => setPickAvatar(false)} />}
          <div className="row">
            <button
              className="btn primary"
              onClick={() =>
                void act(async () => {
                  await backend.teamUpdate(a.id, edit);
                  setEdit(null);
                  setSaved(true);
                })
              }
            >
              {t("common.save")}
            </button>
            <button className="btn ghost" onClick={() => setEdit(null)}>
              {t("common.cancel")}
            </button>
          </div>
        </div>
      ) : (
        <div className="row team-actions">
          {a.status !== "gearchiveerd" && (
            <button className="btn ghost small" onClick={() => setEdit(profileOf(a))} aria-label={`${t("team.edit")} ${a.name}`}>
              <Pencil size={14} aria-hidden /> {t("team.edit")}
            </button>
          )}
          <button className="btn ghost small" onClick={() => void act(() => backend.teamDuplicate(a.id, t("team.copyOf", { name: a.name }).slice(0, 40)))} aria-label={`${t("team.duplicate")} ${a.name}`}>
            <Copy size={14} aria-hidden /> {t("team.duplicate")}
          </button>
          {a.status === "actief" ? (
            <button className="btn ghost small" onClick={() => void changeStatus("gepauzeerd")} aria-label={`${t("team.pause")} ${a.name}`}>
              <Pause size={14} aria-hidden /> {t("team.pause")}
            </button>
          ) : (
            <button className="btn ghost small" onClick={() => void act(() => backend.teamSetStatus(a.id, "actief", null))} aria-label={`${t("team.resume")} ${a.name}`}>
              <Play size={14} aria-hidden /> {t("team.resume")}
            </button>
          )}
          {a.status !== "gearchiveerd" && (
            <button className="btn ghost small" onClick={() => void changeStatus("gearchiveerd")} aria-label={`${t("team.archive")} ${a.name}`}>
              <Archive size={14} aria-hidden /> {t("team.archive")}
            </button>
          )}
          <button className="link small-text" onClick={() => navigate("agents", a.id)}>
            <ShieldCheck size={14} aria-hidden /> {t("team.rights")}
          </button>
        </div>
      )}
      {pending && (
        <div className="stack team-transfer" role="group" aria-label={t("team.transferTo")}>
          <p className="small-text">{t("team.openWork", { name: a.name, tasks: pending.work.tasks, work: pending.work.work, automations: pending.work.automations })}</p>
          <div className="row">
            <select aria-label={t("team.transferTo")} value={to} onChange={(e) => setTo(e.target.value)}>
              <option value="">{t("team.transferTo")}…</option>
              {others.map((x) => (
                <option key={x.id} value={x.id}>
                  {x.name}
                </option>
              ))}
            </select>
            <button
              className="btn"
              disabled={!to}
              onClick={() =>
                void act(async () => {
                  await backend.teamSetStatus(a.id, pending.status, to);
                  setPending(null);
                })
              }
            >
              {t("team.transfer", { action: actionWord(pending.status) })}
            </button>
            <button className="btn ghost" onClick={() => setPending(null)}>
              {t("common.cancel")}
            </button>
          </div>
        </div>
      )}
      {saved && (
        <span className="small-text" role="status">
          {t("team.saved")}
        </span>
      )}
      {error && (
        <span className="error-text small-text" role="alert">
          {error}
        </span>
      )}
    </li>
  );
}

export function MyTeam() {
  const { backend, navigate, onChange } = useApp();
  const { t, tErr } = useT();
  const agentText = useAgentText();
  const [all, setAll] = useState<Agent[] | null>(null);
  const [templates, setTemplates] = useState<TeamTemplate[]>([]);
  const [role, setRole] = useState("");
  const [name, setName] = useState("");
  const [wsName, setWsName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);

  const reload = useCallback(() => {
    backend.teamAll().then(setAll).catch((e) => setError(errorText(e)));
    backend.teamTemplates().then(setTemplates).catch(() => setTemplates([]));
    onChange();
  }, [backend, onChange]);
  useEffect(reload, [reload]);

  const team = (all ?? []).filter((a) => a.id !== "ceo" && a.status !== "sjabloon");
  const groups: ["actief" | "gepauzeerd" | "gearchiveerd", Key][] = [
    ["actief", "team.active"],
    ["gepauzeerd", "team.paused"],
    ["gearchiveerd", "team.archived"],
  ];

  const add = async () => {
    setError(null);
    try {
      const base = agentText(role, "name", templates.find((x) => x.id === role)?.name ?? role);
      await backend.teamAdd(role, { name: name.trim() || base, specialism: "", purpose: "", avatar: "", color: "", language: "", style: "" });
      setRole("");
      setName("");
      reload();
    } catch (e) {
      setError(tErr(errorText(e)));
    }
  };

  const newWorkspace = async () => {
    setError(null);
    try {
      await backend.workspaceCreate(wsName, []);
      setInfo(t("team.newWorkspaceHelp"));
      setWsName("");
    } catch (e) {
      setError(tErr(errorText(e)));
    }
  };

  return (
    <div className="stack my-team">
      <p className="muted">{t("team.intro")}</p>
      <div className="card row team-aria">
        <img src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt="" width={48} height={48} />
        <div className="stack" style={{ gap: 2 }}>
          <b>{t("team.aria")}</b>
          <span className="small-text muted">{t("team.ariaHelp")}</span>
        </div>
      </div>
      <div className="row">
        <button className="btn" onClick={() => navigate("welkom")}>
          <WandSparkles size={15} aria-hidden /> {t("team.personalize")}
        </button>
        <span className="small-text muted">{t("team.personalizeHelp")}</span>
      </div>

      <section className="card stack" aria-label={t("team.add")}>
        <h2 className="section-title">
          <Plus size={16} aria-hidden /> {t("team.add")}
        </h2>
        <p className="small-text muted">{t("team.addHelp")}</p>
        <div className="row">
          <select aria-label={t("wiz.team.chooseRole")} value={role} onChange={(e) => setRole(e.target.value)}>
            <option value="">{t("wiz.team.chooseRole")}</option>
            {templates
              .filter((x) => x.id !== "ceo")
              .map((x) => (
                <option key={x.id} value={x.id}>
                  {agentText(x.id, "name", x.name)}
                  {x.in_team > 0 ? ` (${x.in_team}×)` : ""}
                </option>
              ))}
          </select>
          <input aria-label={t("wiz.team.name")} placeholder={t("wiz.team.name")} value={name} maxLength={40} onChange={(e) => setName(e.target.value)} />
          <button className="btn primary" disabled={!role} onClick={() => void add()}>
            {t("wiz.team.add")}
          </button>
        </div>
      </section>

      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      {all === null ? (
        <p className="muted">{t("common.loading")}</p>
      ) : (
        groups.map(([status, label]) => {
          const list = team.filter((a) => a.status === status);
          if (list.length === 0) return null;
          return (
            <section key={status} className="stack" aria-label={t(label)}>
              <h2 className="section-title">
                {t(label)} ({list.length})
              </h2>
              <ul className="team-list">
                {list.map((a) => (
                  <Member key={a.id} a={a} team={all} templates={templates} onDone={reload} />
                ))}
              </ul>
            </section>
          );
        })
      )}

      <section className="card stack" aria-label={t("team.newWorkspace")}>
        <h2 className="section-title">{t("team.newWorkspace")}</h2>
        <p className="small-text muted">{t("team.newWorkspaceHelp")}</p>
        <div className="row">
          <input aria-label={t("team.newWorkspace")} value={wsName} maxLength={60} onChange={(e) => setWsName(e.target.value)} />
          <button className="btn" disabled={!wsName.trim()} onClick={() => void newWorkspace()}>
            {t("wiz.team.add")}
          </button>
        </div>
        {info && (
          <p className="small-text" role="status">
            {info}
          </p>
        )}
      </section>
    </div>
  );
}
