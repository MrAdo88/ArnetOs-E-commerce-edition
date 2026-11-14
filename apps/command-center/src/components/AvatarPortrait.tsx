import { useId } from "react";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { customizedPreset } from "../lib/avatarLooks";
import type { AvatarCustom } from "../lib/types";

/** Originele 2D-illustratie voor de selectiecatalogus; geen 3D-model. */
export function AvatarPortrait({ avatarId, size = 88, custom }: { avatarId: string; size?: number; custom?: AvatarCustom | null }) {
  const unique = useId().replace(/:/g, "");
  const base = getAvatarPreset(avatarId);
  if (!base) return null;
  const p = customizedPreset(base, custom);
  const gradient = "arnet-portrait-gradient-" + unique;
  const crop = "arnet-portrait-crop-" + unique;
  const curls = p.hairStyle === "curly" || p.hairStyle === "braids";
  const long = p.hairStyle === "long" || p.hairStyle === "braids";
  const veil = p.hairStyle === "hijab";
  const bun = p.hairStyle === "bun";
  const beard = custom && custom.beard >= 0 ? custom.beard > 0 : ["atlas", "malik", "amir", "omar", "elias"].includes(p.id);
  return (
    <svg className="avatar-portrait-preview" viewBox="0 0 120 120" width={size} height={size} role="img" aria-label={"2D-illustratie: " + p.name}>
      <defs>
        <linearGradient id={gradient} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stopColor={p.clothing} />
          <stop offset="100%" stopColor={p.accent} />
        </linearGradient>
        <clipPath id={crop}><circle cx="60" cy="60" r="58" /></clipPath>
      </defs>
      <g clipPath={"url(#" + crop + ")"}>
        <rect x="0" y="0" width="120" height="120" fill={"url(#" + gradient + ")"} />
        <circle cx="95" cy="18" r="45" fill="#ffffff" opacity=".08" />
        <ellipse cx="60" cy="126" rx="61" ry="47" fill={p.clothing} />
        <path d="M20 116 Q28 89 60 86 Q92 89 100 116" fill={p.clothing} stroke={p.accent} strokeWidth="3" />
        <rect x="48" y="77" width="24" height="23" rx="10" fill={p.skin} />
        {(long || veil) && <path d="M29 50 Q25 16 59 13 Q98 12 92 56 L99 110 L79 106 L77 58 L42 58 L42 106 L23 109 Z" fill={p.hair} />}
        {bun && <circle cx="84" cy="27" r="17" fill={p.hair} />}
        <ellipse cx="60" cy="52" rx="33" ry="38" fill={p.hair} />
        <ellipse cx="60" cy="57" rx="28" ry="32" fill={p.skin} />
        {!veil && <path d="M32 49 Q35 20 59 19 Q86 17 88 48 L78 39 Q60 48 43 39 Z" fill={p.hair} />}
        {curls && Array.from({ length: 8 }, (_, i) => <circle key={i} cx={32 + i * 8} cy={31 + (i % 2) * 4} r={8} fill={p.hair} />)}
        {p.hairStyle === "braids" && <>
          <path d="M32 41 Q20 66 26 98 M87 41 Q100 66 94 98" fill="none" stroke={p.hair} strokeWidth="7" strokeLinecap="round" />
          <path d="M32 45 L23 61 L30 76 L24 92 M88 45 L96 61 L89 76 L96 92" fill="none" stroke={p.accent} strokeOpacity=".5" strokeWidth="2" />
        </>}
        {veil && <path d="M29 46 Q28 9 60 14 Q95 12 92 50 L87 111 L75 111 L82 67 Q93 40 78 29 Q60 17 43 31 Q27 46 37 68 L42 111 L29 111 Z" fill={p.hair} />}
        <path d="M41 52 Q48 48 53 51 M67 51 Q74 48 81 52" fill="none" stroke={p.hair} strokeWidth="2.5" strokeLinecap="round" />
        <ellipse cx="47" cy="56" rx="3" ry="3.5" fill="#20232b" />
        <ellipse cx="73" cy="56" rx="3" ry="3.5" fill="#20232b" />
        <path d="M60 60 L57 70 L62 71" fill="none" stroke="#7b5047" strokeOpacity=".5" strokeWidth="1.5" strokeLinecap="round" />
        {beard && <path d="M37 69 Q42 86 60 90 Q79 86 83 69 Q74 85 60 85 Q46 85 37 69" fill={p.hair} opacity=".55" />}
        <path d="M51 76 Q60 82 69 76" fill="none" stroke="#7e4148" strokeWidth="2" strokeLinecap="round" />
        {p.glasses && <g stroke="#26364b" strokeWidth="2" fill="none">
          <rect x="35" y="50" width="22" height="15" rx="5" />
          <rect x="63" y="50" width="22" height="15" rx="5" />
          <path d="M57 55 Q60 53 63 55 M34 55 L28 53 M86 55 L92 53" />
        </g>}
        <path d="M48 96 L60 109 L72 96" stroke={p.accent} strokeWidth="2.5" strokeLinecap="round" fill="none" />
      </g>
      <circle cx="60" cy="60" r="58" fill="none" stroke={p.accent} strokeWidth="2" strokeOpacity=".8" />
    </svg>
  );
}
