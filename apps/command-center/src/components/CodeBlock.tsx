import { Fragment, useState, type ReactNode } from "react";
import { Check, Code2, Copy } from "lucide-react";
import { linkify } from "./ChatLink";

/**
 * Codekaart in de ARIA-chat (B413): code, diffs en gelezen broncode als code, niet als losse tekst.
 * Kop met de taal en een knop Kopiëren, kleuren per soort woord, regelnummers bij gelezen bestanden,
 * groen/rood bij een diff. Alleen opmaak: er wordt niets uitgevoerd en er komt geen HTML uit de tekst in.
 */

type Fam = "c" | "jsx" | "hash" | "html" | "css" | "json" | "sql" | "plain";

const LANGS: Record<string, { label: string; fam: Fam }> = {
  ts: { label: "TypeScript", fam: "c" },
  typescript: { label: "TypeScript", fam: "c" },
  tsx: { label: "TypeScript", fam: "jsx" },
  js: { label: "JavaScript", fam: "c" },
  javascript: { label: "JavaScript", fam: "c" },
  mjs: { label: "JavaScript", fam: "c" },
  cjs: { label: "JavaScript", fam: "c" },
  jsx: { label: "JavaScript", fam: "jsx" },
  rs: { label: "Rust", fam: "c" },
  rust: { label: "Rust", fam: "c" },
  java: { label: "Java", fam: "c" },
  kt: { label: "Kotlin", fam: "c" },
  kotlin: { label: "Kotlin", fam: "c" },
  swift: { label: "Swift", fam: "c" },
  go: { label: "Go", fam: "c" },
  c: { label: "C", fam: "c" },
  h: { label: "C", fam: "c" },
  cpp: { label: "C++", fam: "c" },
  "c++": { label: "C++", fam: "c" },
  cs: { label: "C#", fam: "c" },
  csharp: { label: "C#", fam: "c" },
  php: { label: "PHP", fam: "c" },
  dart: { label: "Dart", fam: "c" },
  py: { label: "Python", fam: "hash" },
  python: { label: "Python", fam: "hash" },
  rb: { label: "Ruby", fam: "hash" },
  ruby: { label: "Ruby", fam: "hash" },
  sh: { label: "Bash", fam: "hash" },
  bash: { label: "Bash", fam: "hash" },
  shell: { label: "Bash", fam: "hash" },
  zsh: { label: "Bash", fam: "hash" },
  ps1: { label: "PowerShell", fam: "hash" },
  powershell: { label: "PowerShell", fam: "hash" },
  pwsh: { label: "PowerShell", fam: "hash" },
  yaml: { label: "YAML", fam: "hash" },
  yml: { label: "YAML", fam: "hash" },
  toml: { label: "TOML", fam: "hash" },
  dockerfile: { label: "Dockerfile", fam: "hash" },
  html: { label: "HTML", fam: "html" },
  xml: { label: "XML", fam: "html" },
  svg: { label: "SVG", fam: "html" },
  vue: { label: "Vue", fam: "html" },
  css: { label: "CSS", fam: "css" },
  scss: { label: "SCSS", fam: "css" },
  json: { label: "JSON", fam: "json" },
  sql: { label: "SQL", fam: "sql" },
  md: { label: "Markdown", fam: "plain" },
  markdown: { label: "Markdown", fam: "plain" },
  text: { label: "Tekst", fam: "plain" },
  txt: { label: "Tekst", fam: "plain" },
  diff: { label: "Diff", fam: "plain" },
  patch: { label: "Diff", fam: "plain" },
};

/** Taal uit een codeblok-label ("tsx", "```rust") of een bestandsnaam ("src/a/Chat.tsx"). */
export function langOf(tagOrPath: string | undefined): { key: string; label: string; fam: Fam } {
  const raw = (tagOrPath ?? "").trim().toLowerCase();
  if (!raw) return { key: "", label: "Code", fam: "c" };
  const base = raw.split(/[\\/]/).pop() ?? raw;
  if (base === "dockerfile") return { key: "dockerfile", ...LANGS.dockerfile };
  const ext = base.includes(".") ? base.split(".").pop()! : base;
  const hit = LANGS[ext] ?? LANGS[raw];
  if (hit) return { key: ext in LANGS ? ext : raw, ...hit };
  return { key: raw, label: raw.length <= 16 ? raw : "Code", fam: "plain" };
}

const KW_C = new Set(
  (
    "abstract as async await break case catch class const continue crate debugger declare default delete do dyn else enum export extends " +
    "extern false final finally fn for from func function go if impl implements import in instanceof interface is let loop match mod move " +
    "mut namespace new null nil package private protected pub public readonly ref return satisfies self Self static struct super switch " +
    "this throw throws trait true try type typeof undefined unsafe use var void where while with yield"
  ).split(" "),
);
const KW_HASH = new Set(
  (
    "and as assert async await break case class continue def del do done echo elif else end esac except exit export False fi finally for " +
    "from function global if import in is lambda local None nonlocal not or param pass raise return then True try until while with yield " +
    "true false null"
  ).split(" "),
);
const KW_SQL = new Set(
  "select from where and or not insert into values update set delete create table index view drop alter add join left right inner outer on group by order having limit offset as distinct null is in like between case when then else end primary key references default union all".split(
    " ",
  ),
);

export type Tok = { c: string | null; s: string };

const STR = String.raw`"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?|` + "`(?:\\\\.|[^`\\\\])*`?";
const NUM = String.raw`\b(?:0x[\da-fA-F_]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)\b`;
const WORD = String.raw`[A-Za-z_$][\w$]*`;

/** Rust: 'a is een lifetime, geen tekst; alleen 'x' (één teken) is een teken-literal. */
const STR_RS = String.raw`"(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\\n])'`;

function patternFor(fam: Fam, rust = false): RegExp | null {
  switch (fam) {
    case "c":
      return new RegExp(String.raw`(\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$))|(${rust ? STR_RS : STR})|(${NUM})|(${WORD})`, "g");
    case "jsx":
      return new RegExp(String.raw`(\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$))|(${STR})|(${NUM})|(<\/?[A-Za-z][\w.:-]*>?|\/>)|((?<=\s)[A-Za-z_:-]+(?==[{"']))|(${WORD})`, "g");
    case "hash":
      return new RegExp(String.raw`((?<![\w$&])#[^\n]*)|(${STR})|(${NUM})|(\$[\w{}]+)|(${WORD})`, "g");
    case "html":
      return new RegExp(String.raw`(<!--[\s\S]*?(?:-->|$))|("[^"\n]*"?|'[^'\n]*'?)|(<\/?[A-Za-z][\w.:-]*>?|\/>)|((?<=\s)[A-Za-z_:@-]+(?==))`, "g");
    case "css":
      return new RegExp(String.raw`(\/\*[\s\S]*?(?:\*\/|$))|(${STR})|(#[\da-fA-F]{3,8}\b|-?\d+(?:\.\d+)?(?:px|em|rem|%|vh|vw|s|ms|deg)?)|([\w-]+(?=\s*:[^:]))|(@[\w-]+|![\w]+)`, "g");
    case "json":
      return new RegExp(String.raw`("(?:\\.|[^"\\\n])*"(?=\s*:))|("(?:\\.|[^"\\\n])*"?)|(-?${NUM})|(\b(?:true|false|null)\b)`, "g");
    case "sql":
      return new RegExp(String.raw`(--[^\n]*)|('(?:''|[^'\n])*'?)|(${NUM})|(${WORD})`, "g");
    default:
      return null;
  }
}

/** Code in stukjes met een kleurklasse (null = gewone tekst). Samengevoegd geeft het precies de invoer terug. */
export function tokenize(code: string, lang: string): Tok[] {
  const { fam, key } = langOf(lang);
  const re = patternFor(fam, key === "rs" || key === "rust");
  if (!re) return [{ c: null, s: code }];
  const out: Tok[] = [];
  let last = 0;
  const push = (c: string | null, s: string) => {
    if (!s) return;
    const prev = out[out.length - 1];
    if (prev && prev.c === c) prev.s += s;
    else out.push({ c, s });
  };
  for (const m of code.matchAll(re)) {
    const at = m.index ?? 0;
    if (m[0] === "") continue;
    push(null, code.slice(last, at));
    last = at + m[0].length;
    const g = m.slice(1);
    const s = m[0];
    let c: string | null = null;
    if (fam === "c" || fam === "jsx") {
      const [com, str, num] = g;
      const tag = fam === "jsx" ? g[3] : undefined;
      const attr = fam === "jsx" ? g[4] : undefined;
      const word = fam === "jsx" ? g[5] : g[3];
      if (com) c = "tk-com";
      else if (str) c = "tk-str";
      else if (num) c = "tk-num";
      else if (tag) c = "tk-tag";
      else if (attr) c = "tk-attr";
      else if (word) {
        const next = code.slice(last).match(/^\s*(\(|!\(|::<)/);
        // Een woord met hoofdletter is alleen een type waar code een type verwacht ("x: Foo", "new Foo", "Foo.bar",
        // "Foo<T>", "Foo::"), niet in gewone tekst tussen JSX-tags ("<button>Back</button>").
        const before = code.slice(Math.max(0, at - 24), at);
        const typePlace = /(?:[:<|&,(]\s*|\b(?:new|extends|implements|as|type|interface|class|enum|struct|trait|impl|for|dyn)\s+)$/.test(before) || /^(?:\.|<(?![/\s])|::)/.test(code.slice(last));
        c = KW_C.has(s) ? "tk-kw" : next ? "tk-fn" : /^[A-Z][a-z0-9]/.test(s) && typePlace ? "tk-type" : null;
      }
    } else if (fam === "hash") {
      const [com, str, num, vr, word] = g;
      c = com ? "tk-com" : str ? "tk-str" : num ? "tk-num" : vr ? "tk-attr" : word && KW_HASH.has(s) ? "tk-kw" : word && /^\s*\(/.test(code.slice(last)) ? "tk-fn" : null;
    } else if (fam === "html") {
      const [com, str, tag, attr] = g;
      c = com ? "tk-com" : str ? "tk-str" : tag ? "tk-tag" : attr ? "tk-attr" : null;
    } else if (fam === "css") {
      const [com, str, num, prop, at2] = g;
      c = com ? "tk-com" : str ? "tk-str" : num ? "tk-num" : prop ? "tk-attr" : at2 ? "tk-kw" : null;
    } else if (fam === "json") {
      const [k, str, num, lit] = g;
      c = k ? "tk-attr" : str ? "tk-str" : num ? "tk-num" : lit ? "tk-kw" : null;
    } else if (fam === "sql") {
      const [com, str, num, word] = g;
      c = com ? "tk-com" : str ? "tk-str" : num ? "tk-num" : word && KW_SQL.has(s.toLowerCase()) ? "tk-kw" : null;
    }
    push(c, s);
  }
  push(null, code.slice(last));
  return out;
}

/** Stukjes per regel (een stuk dat over meer regels loopt, zoals een blokcommentaar, wordt gesplitst). */
function toLines(toks: Tok[]): Tok[][] {
  const lines: Tok[][] = [[]];
  for (const t of toks) {
    const parts = t.s.split("\n");
    parts.forEach((p, i) => {
      if (i > 0) lines.push([]);
      if (p) lines[lines.length - 1].push({ c: t.c, s: p });
    });
  }
  return lines;
}

function renderToks(toks: Tok[], k: string): ReactNode {
  return toks.map((t, i) =>
    t.c ? (
      <span key={`${k}-${i}`} className={t.c}>
        {t.s}
      </span>
    ) : (
      <Fragment key={`${k}-${i}`}>{t.s}</Fragment>
    ),
  );
}

/** Taal van een diff uit de kop "+++ b/pad.tsx" (of "--- a/pad.tsx"). */
function diffLang(code: string): string {
  const m = /^(?:\+\+\+|---) (?:[ab]\/)?(\S+)/m.exec(code);
  return m ? m[1] : "";
}

export function isDiff(lang: string, code: string): boolean {
  const k = lang.trim().toLowerCase();
  if (k === "diff" || k === "patch") return true;
  return !k && /^(?:--- |\+\+\+ |@@ )/m.test(code) && /^[+-](?![+-]{2} )/m.test(code);
}

export function CodeBlock({ code, lang = "", gutter, title }: { code: string; lang?: string; gutter?: (string | null)[]; title?: string }) {
  const [copied, setCopied] = useState(false);
  const [failed, setFailed] = useState(false);
  const diff = isDiff(lang, code);
  const info = diff ? { label: "Diff" } : langOf(lang);
  const body = code.replace(/\n+$/, "");
  const copy = async () => {
    try {
      await navigator.clipboard?.writeText(body);
      setCopied(true);
      setFailed(false);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setFailed(true);
    }
  };
  let rows: ReactNode[];
  if (diff) {
    const inner = diffLang(body);
    rows = body.split("\n").map((l, i) => {
      const kind = /^(?:\+\+\+|---) /.test(l) ? "file" : l.startsWith("@@") ? "hunk" : l.startsWith("+") ? "add" : l.startsWith("-") ? "del" : "ctx";
      const sign = kind === "add" || kind === "del" || (kind === "ctx" && l.startsWith(" ")) ? l.slice(0, 1) : "";
      const rest = sign ? l.slice(1) : l;
      return (
        <div key={i} className={`cb-line cb-${kind}`}>
          {kind === "file" || kind === "hunk" ? rest : (
            <>
              <span className="cb-sign" aria-hidden>
                {sign === " " ? " " : sign}
              </span>
              {renderToks(tokenize(rest, inner), `d${i}`)}
            </>
          )}
        </div>
      );
    });
  } else {
    rows = toLines(tokenize(body, lang)).map((toks, i) => (
      <div key={i} className="cb-line">
        {gutter && (
          <span className="cb-num" aria-hidden>
            {gutter[i] ?? ""}
          </span>
        )}
        {toks.length ? renderToks(toks, `l${i}`) : " "}
      </div>
    ));
  }
  return (
    <figure className="cb" aria-label={`Codeblok: ${title ? `${title} (${info.label})` : info.label}`}>
      <figcaption className="cb-head">
        <span className="cb-lang">
          <Code2 size={15} aria-hidden /> {info.label}
          {title && <span className="cb-title" title={title}>{title}</span>}
        </span>
        <button type="button" className="cb-btn" onClick={() => void copy()} aria-label={copied ? "Gekopieerd" : "Code kopiëren"} title={failed ? "Kopiëren lukte niet in dit venster" : "Kopiëren"}>
          {copied ? <Check size={15} aria-hidden /> : <Copy size={15} aria-hidden />}
          <span>{copied ? "Gekopieerd" : failed ? "Lukte niet" : "Kopiëren"}</span>
        </button>
      </figcaption>
      <pre className="cb-body" tabIndex={0}>
        <code>{rows}</code>
      </pre>
    </figure>
  );
}

const FENCE_RE = /(^|\n)[ \t]*```([^\n`]*)\n([\s\S]*?)(?:\n[ \t]*```[ \t]*(?=\n|$)|$)/g;

/**
 * Een gewone stapmelding met code erin: stukken tussen ``` als codekaart, de rest als tekst met links.
 * Ook een gelezen stuk broncode ("pad, regels 120-230 van 327:" en dan "120: …") en zoektreffers
 * ("pad:12: …") worden een codekaart, met de regelnummers in een eigen kolom.
 */
export function MessageWithCode({ text }: { text: string }): ReactNode {
  const read = /^([^\n]+?), regels (\d+)-(\d+) van \d+:\n((?:\d+: [^\n]*(?:\n|$))+)([\s\S]*)$/.exec(text);
  if (read) {
    const [, path, , , body, tail] = read;
    const lines = body.replace(/\n$/, "").split("\n");
    const gutter = lines.map((l) => l.slice(0, l.indexOf(":")));
    const code = lines.map((l) => l.slice(l.indexOf(":") + 2)).join("\n");
    return (
      <>
        <span>{linkify(text.slice(0, text.indexOf(":\n") + 1))}</span>
        <CodeBlock code={code} lang={path} gutter={gutter} title={path} />
        {tail.trim() && <span>{linkify(tail.trim())}</span>}
      </>
    );
  }
  const hits = text.split("\n");
  const hitRe = /^([\w@./\\-]+\.[\w]+):(\d+): (.*)$/;
  const first = hits.findIndex((l) => hitRe.test(l));
  if (first >= 0 && hits.filter((l) => hitRe.test(l)).length >= 2) {
    let end = first;
    while (end < hits.length && hitRe.test(hits[end])) end++;
    const block = hits.slice(first, end).map((l) => hitRe.exec(l)!);
    const gutter = block.map((m) => `${m[1].split(/[\\/]/).pop()}:${m[2]}`);
    const langs = new Set(block.map((m) => langOf(m[1]).key));
    return (
      <>
        {first > 0 && <span>{linkify(hits.slice(0, first).join("\n"))}</span>}
        <CodeBlock code={block.map((m) => m[3]).join("\n")} lang={langs.size === 1 ? block[0][1] : ""} gutter={gutter} title="Zoektreffers" />
        {end < hits.length && <span>{linkify(hits.slice(end).join("\n"))}</span>}
      </>
    );
  }
  if (!text.includes("```")) return linkify(text);
  const out: ReactNode[] = [];
  let last = 0;
  let n = 0;
  for (const m of text.matchAll(FENCE_RE)) {
    const at = (m.index ?? 0) + m[1].length;
    const before = text.slice(last, at).trim();
    if (before) out.push(<span key={`t${n++}`}>{linkify(before, `m${n}`)}</span>);
    out.push(<CodeBlock key={`c${n++}`} code={m[3]} lang={m[2].trim()} />);
    last = (m.index ?? 0) + m[0].length;
  }
  const rest = text.slice(last).trim();
  if (rest) out.push(<span key={`t${n++}`}>{linkify(rest, `m${n}`)}</span>);
  return <>{out}</>;
}
