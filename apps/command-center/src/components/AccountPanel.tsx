import { useEffect, useState } from "react";
import { LogIn, LogOut, UserPlus } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { useT } from "../i18n";
import type { AccountStatus, AuthOptions } from "../lib/types";
import { BrandIcon } from "./BrandIcon";

// ARNET-account (B100, teams fase C): inloggen, registreren met bevestigingsmail, wachtwoord herstellen
// met een code, en Apple/Google/GitHub via de systeembrowser. Alleen aanmelders die in het
// Supabase-project echt aan staan krijgen een knop (geen demo-login die niet werkt). Werken zonder
// account blijft altijd kunnen.

type Mode = "signin" | "signup" | "forgot";
const PROVIDER_NAME = { apple: "Apple", google: "Google", github: "GitHub" } as const;

export function AccountPanel({ compact = false }: { compact?: boolean }) {
  const { backend } = useApp();
  const { t, tErr } = useT();
  const [options, setOptions] = useState<AuthOptions | null>(null);
  const [status, setStatus] = useState<AccountStatus | null>(null);
  const [mode, setMode] = useState<Mode>("signin");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");
  const [codeSent, setCodeSent] = useState(false);
  const [confirm, setConfirm] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    backend.accountOptions().then(setOptions).catch((e) => setOptions({ configured: false, email: false, signup: false, providers: [], message: errorText(e) }));
    backend.accountStatus().then(setStatus).catch(() => setStatus(null));
  }, [backend]);

  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    setInfo(null);
    try {
      await f();
    } catch (e) {
      setError(tErr(errorText(e)));
    } finally {
      setBusy(false);
    }
  };

  if (!options) return <p className="muted">{t("common.loading")}</p>;

  if (status?.signed_in && status.account) {
    return (
      <div className="stack">
        <p role="status">{t("acc.signedIn", { email: status.account.email })}</p>
        <button
          className="btn ghost"
          disabled={busy}
          onClick={() =>
            void run(async () => {
              await backend.accountSignOut();
              setStatus({ signed_in: false, account: null, organizations: [], message: null });
            })
          }
        >
          <LogOut size={16} aria-hidden /> {t("acc.signOut")}
        </button>
      </div>
    );
  }

  return (
    <div className="stack account-panel">
      {compact && <h3 className="onb-q">{t("acc.question")}</h3>}
      <p className="small-text muted">{t("acc.why")}</p>
      {!options.configured ? (
        <p className="small-text" role="note">
          {t("acc.notConfigured")}
        </p>
      ) : (
        <>
          {options.providers.length > 0 ? (
            <div className="stack">
              {options.providers.map((p) => (
                <button
                  key={p}
                  className="btn account-provider"
                  disabled={busy}
                  onClick={() =>
                    void run(async () => {
                      setInfo(t("acc.browser"));
                      setStatus(await backend.accountOauth(p));
                    })
                  }
                >
                  <BrandIcon name={p} size={18} /> {t("acc.continueWith", { provider: PROVIDER_NAME[p] })}
                </button>
              ))}
              <p className="small-text muted">{t("acc.providerNote", { provider: options.providers.map((p) => PROVIDER_NAME[p]).join(" / ") })}</p>
            </div>
          ) : (
            <p className="small-text muted">{t("acc.noProviders")}</p>
          )}
          <div className="row" role="tablist" aria-label={t("acc.question")}>
            {(["signin", ...(options.signup ? ["signup"] : [])] as Mode[]).map((m) => (
              <button key={m} role="tab" aria-selected={mode === m} className={`btn ${mode === m ? "primary" : "ghost"}`} onClick={() => setMode(m)}>
                {m === "signin" ? t("acc.signIn") : t("acc.signUp")}
              </button>
            ))}
          </div>
          {confirm ? (
            <div className="stack" role="status">
              <p>{t("acc.checkMail", { email: confirm })}</p>
              <button className="btn ghost" disabled={busy} onClick={() => void run(async () => (await backend.accountResend(confirm), setInfo(t("acc.resent"))))}>
                {t("acc.resend")}
              </button>
            </div>
          ) : (
            <>
              <label className="field">
                <span>{t("acc.email")}</span>
                <input type="email" autoComplete="username" aria-label={t("acc.email")} value={email} onChange={(e) => setEmail(e.target.value)} />
              </label>
              {mode !== "forgot" && (
                <label className="field">
                  <span>{t("acc.password")}</span>
                  <input
                    type="password"
                    autoComplete={mode === "signup" ? "new-password" : "current-password"}
                    aria-label={t("acc.password")}
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                  />
                  <small className="muted">{t("acc.passwordHelp")}</small>
                </label>
              )}
              {mode === "signin" && (
                <div className="row">
                  <button
                    className="btn"
                    disabled={busy || !email || !password}
                    onClick={() =>
                      void run(async () => {
                        const s = await backend.accountSignIn(email, password);
                        setPassword("");
                        setStatus(s);
                      })
                    }
                  >
                    <LogIn size={16} aria-hidden /> {t("acc.signIn")}
                  </button>
                  <button className="link small-text" onClick={() => setMode("forgot")}>
                    {t("acc.forgot")}
                  </button>
                </div>
              )}
              {mode === "signup" && (
                <button
                  className="btn"
                  disabled={busy || !email || !password}
                  onClick={() =>
                    void run(async () => {
                      const r = await backend.accountSignUp(email, password);
                      setPassword("");
                      if (r.needs_confirmation) setConfirm(email.trim());
                      else setStatus(r.status);
                    })
                  }
                >
                  <UserPlus size={16} aria-hidden /> {t("acc.signUp")}
                </button>
              )}
              {mode === "forgot" && (
                <div className="stack">
                  {!codeSent ? (
                    <button className="btn" disabled={busy || !email} onClick={() => void run(async () => (await backend.accountRecover(email), setCodeSent(true), setInfo(t("acc.codeSent"))))}>
                      {t("acc.sendCode")}
                    </button>
                  ) : (
                    <>
                      <label className="field">
                        <span>{t("acc.code")}</span>
                        <input inputMode="numeric" autoComplete="one-time-code" aria-label={t("acc.code")} value={code} onChange={(e) => setCode(e.target.value)} />
                      </label>
                      <label className="field">
                        <span>{t("acc.newPassword")}</span>
                        <input type="password" autoComplete="new-password" aria-label={t("acc.newPassword")} value={password} onChange={(e) => setPassword(e.target.value)} />
                      </label>
                      <button
                        className="btn"
                        disabled={busy || !code || !password}
                        onClick={() =>
                          void run(async () => {
                            const s = await backend.accountResetPassword(email, code, password);
                            setPassword("");
                            setCode("");
                            setStatus(s);
                          })
                        }
                      >
                        {t("acc.setPassword")}
                      </button>
                    </>
                  )}
                  <button className="link small-text" onClick={() => (setMode("signin"), setCodeSent(false))}>
                    {t("common.back")}
                  </button>
                </div>
              )}
            </>
          )}
        </>
      )}
      {info && (
        <p className="small-text" role="status">
          {info}
        </p>
      )}
      {error && (
        <p className="error-text small-text" role="alert">
          {error}
        </p>
      )}
      <p className="small-text muted">
        <b>{t("acc.local")}</b> — {t("acc.localHelp")}
      </p>
    </div>
  );
}
