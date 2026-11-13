/** ARNET Avatar Collection v1.0 — 26 vrije presets voor alle agents.
 * Dit is metadata voor de catalogus; de previews zijn originele 2D-illustraties.
 * Echte 3D-assets en animaties worden in een aparte fase toegevoegd.
 */
export type AvatarGender = "man" | "vrouw";
export type AvatarStyle = "professioneel" | "creatief" | "gaming" | "casual" | "futuristisch";
export type AvatarHair = "short" | "long" | "curly" | "braids" | "bun" | "hijab";

export interface AvatarPreset {
  id: string;
  name: string;
  gender: AvatarGender;
  style: AvatarStyle;
  role: string;
  description: string;
  skin: string;
  hair: string;
  clothing: string;
  accent: string;
  hairStyle: AvatarHair;
  glasses: boolean;
}

export const AVATAR_PRESETS: readonly AvatarPreset[] = [
  {
    "id": "atlas",
    "name": "Atlas",
    "gender": "man",
    "style": "professioneel",
    "role": "Executive",
    "description": "Zelfverzekerd, zakelijk en stijlvol",
    "skin": "#dfaa82",
    "hair": "#3a241d",
    "clothing": "#292d41",
    "accent": "#74b1ff",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "kai",
    "name": "Kai",
    "gender": "man",
    "style": "futuristisch",
    "role": "Tech Innovator",
    "description": "Minimalistisch, modern en technisch",
    "skin": "#efd0aa",
    "hair": "#222633",
    "clothing": "#1b4c63",
    "accent": "#2be2ca",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "malik",
    "name": "Malik",
    "gender": "man",
    "style": "creatief",
    "role": "Urban Creator",
    "description": "Creatief, urban en energiek",
    "skin": "#734329",
    "hair": "#201914",
    "clothing": "#5744ae",
    "accent": "#f6b14b",
    "hairStyle": "curly",
    "glasses": false
  },
  {
    "id": "leo",
    "name": "Leo",
    "gender": "man",
    "style": "gaming",
    "role": "Gaming Pro",
    "description": "Esports en een futuristische hoodie",
    "skin": "#d5a47d",
    "hair": "#493025",
    "clothing": "#24293a",
    "accent": "#bd64ff",
    "hairStyle": "curly",
    "glasses": false
  },
  {
    "id": "amir",
    "name": "Amir",
    "gender": "man",
    "style": "professioneel",
    "role": "Modern Professional",
    "description": "Elegant, verzorgd en toegankelijk",
    "skin": "#b98762",
    "hair": "#211b1c",
    "clothing": "#264b58",
    "accent": "#62c8dc",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "dante",
    "name": "Dante",
    "gender": "man",
    "style": "creatief",
    "role": "Creative Artist",
    "description": "Artistiek, uitgesproken en eigenzinnig",
    "skin": "#b4795e",
    "hair": "#231c27",
    "clothing": "#723e63",
    "accent": "#e4a7ff",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "hugo",
    "name": "Hugo",
    "gender": "man",
    "style": "professioneel",
    "role": "Distinguished Gentleman",
    "description": "Ervaren, rustig en vriendelijk",
    "skin": "#d7af92",
    "hair": "#c5ccd4",
    "clothing": "#334254",
    "accent": "#8ab7df",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "ravi",
    "name": "Ravi",
    "gender": "man",
    "style": "professioneel",
    "role": "Smart Analyst",
    "description": "Analytisch en vriendelijk smart casual",
    "skin": "#a66a4c",
    "hair": "#1d1e24",
    "clothing": "#295d57",
    "accent": "#8cdfbc",
    "hairStyle": "short",
    "glasses": true
  },
  {
    "id": "noah",
    "name": "Noah",
    "gender": "man",
    "style": "casual",
    "role": "Everyday Companion",
    "description": "Warm, informeel en benaderbaar",
    "skin": "#e4b790",
    "hair": "#76513b",
    "clothing": "#3c6688",
    "accent": "#b7c7ff",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "elias",
    "name": "Elias",
    "gender": "man",
    "style": "professioneel",
    "role": "Premium Minimalist",
    "description": "Ingetogen, stijlvol en modern",
    "skin": "#ae7658",
    "hair": "#322a24",
    "clothing": "#313642",
    "accent": "#f5cc84",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "samuel",
    "name": "Samuel",
    "gender": "man",
    "style": "professioneel",
    "role": "Inclusive Professional",
    "description": "Professioneel met een ontspannen uitstraling",
    "skin": "#603e2c",
    "hair": "#191b20",
    "clothing": "#475a75",
    "accent": "#80b3ff",
    "hairStyle": "curly",
    "glasses": false
  },
  {
    "id": "jin",
    "name": "Jin",
    "gender": "man",
    "style": "gaming",
    "role": "Anime-Tech Hybrid",
    "description": "Expressief, technisch en avontuurlijk",
    "skin": "#eac4a2",
    "hair": "#171e32",
    "clothing": "#273354",
    "accent": "#65b8ff",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "omar",
    "name": "Omar",
    "gender": "man",
    "style": "professioneel",
    "role": "Experienced Entrepreneur",
    "description": "Ervaren ondernemer, warm en stijlvol",
    "skin": "#b07c59",
    "hair": "#3b3331",
    "clothing": "#394050",
    "accent": "#ddb382",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "maya",
    "name": "Maya",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Executive Leader",
    "description": "Krachtig, elegant en zakelijk",
    "skin": "#8a5136",
    "hair": "#1d1c22",
    "clothing": "#343d55",
    "accent": "#9bafff",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "amina",
    "name": "Amina",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Modest Professional",
    "description": "Elegant, modern en bescheiden",
    "skin": "#b47e5e",
    "hair": "#282333",
    "clothing": "#293b4b",
    "accent": "#ad9df9",
    "hairStyle": "hijab",
    "glasses": false
  },
  {
    "id": "zoe",
    "name": "Zoe",
    "gender": "vrouw",
    "style": "creatief",
    "role": "Digital Creator",
    "description": "Kleurrijk, trendy en expressief",
    "skin": "#ecc19c",
    "hair": "#d8b48a",
    "clothing": "#9179c2",
    "accent": "#f7b0dc",
    "hairStyle": "bun",
    "glasses": true
  },
  {
    "id": "nia",
    "name": "Nia",
    "gender": "vrouw",
    "style": "gaming",
    "role": "Urban Streamer",
    "description": "Streetwear, gaming en zelfvertrouwen",
    "skin": "#75462f",
    "hair": "#201b21",
    "clothing": "#4f3d74",
    "accent": "#eb7ad9",
    "hairStyle": "braids",
    "glasses": false
  },
  {
    "id": "sofia",
    "name": "Sofia",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Entrepreneur",
    "description": "Chic, sterk en ondernemend",
    "skin": "#d7a27e",
    "hair": "#49352b",
    "clothing": "#37394e",
    "accent": "#eecfa6",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "hana",
    "name": "Hana",
    "gender": "vrouw",
    "style": "futuristisch",
    "role": "Technology Specialist",
    "description": "Strak, slim en innovatief",
    "skin": "#ecc7a9",
    "hair": "#1c2230",
    "clothing": "#244453",
    "accent": "#80edff",
    "hairStyle": "short",
    "glasses": false
  },
  {
    "id": "valentina",
    "name": "Valentina",
    "gender": "vrouw",
    "style": "creatief",
    "role": "Creative Designer",
    "description": "Artistiek, warm en expressief",
    "skin": "#c78f70",
    "hair": "#643b37",
    "clothing": "#7f4e62",
    "accent": "#ffca92",
    "hairStyle": "curly",
    "glasses": false
  },
  {
    "id": "iris",
    "name": "Iris",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Distinguished Lady",
    "description": "Ervaren, elegant en zacht",
    "skin": "#dfbaa5",
    "hair": "#c8cedc",
    "clothing": "#445266",
    "accent": "#a7d1fb",
    "hairStyle": "bun",
    "glasses": false
  },
  {
    "id": "elena",
    "name": "Elena",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Academic Professional",
    "description": "Slim, professioneel en vriendelijk",
    "skin": "#e0b594",
    "hair": "#594435",
    "clothing": "#395d67",
    "accent": "#b9e0d3",
    "hairStyle": "long",
    "glasses": true
  },
  {
    "id": "aya",
    "name": "Aya",
    "gender": "vrouw",
    "style": "gaming",
    "role": "Anime Gaming",
    "description": "Speels, futuristisch en expressief",
    "skin": "#e4ba98",
    "hair": "#242d50",
    "clothing": "#6345a1",
    "accent": "#bba6ff",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "grace",
    "name": "Grace",
    "gender": "vrouw",
    "style": "professioneel",
    "role": "Inclusive Professional",
    "description": "Warm, elegant en zelfverzekerd",
    "skin": "#57362b",
    "hair": "#201b23",
    "clothing": "#435369",
    "accent": "#b7d5eb",
    "hairStyle": "curly",
    "glasses": true
  },
  {
    "id": "luna",
    "name": "Luna",
    "gender": "vrouw",
    "style": "futuristisch",
    "role": "Futuristic AI",
    "description": "Sci-fi, holografisch en modern",
    "skin": "#cfabc1",
    "hair": "#dad7f3",
    "clothing": "#34305a",
    "accent": "#ad80ff",
    "hairStyle": "long",
    "glasses": false
  },
  {
    "id": "priya",
    "name": "Priya",
    "gender": "vrouw",
    "style": "casual",
    "role": "Friendly Innovator",
    "description": "Vriendelijk, spontaan en nieuwsgierig",
    "skin": "#a77458",
    "hair": "#242026",
    "clothing": "#3b6874",
    "accent": "#9ae6d1",
    "hairStyle": "braids",
    "glasses": false
  }
];

export function getAvatarPreset(id: string | null | undefined): AvatarPreset | undefined {
  return AVATAR_PRESETS.find((avatar) => avatar.id === id);
}

export const AVATAR_STYLES: readonly AvatarStyle[] = ["professioneel", "creatief", "gaming", "casual", "futuristisch"];
