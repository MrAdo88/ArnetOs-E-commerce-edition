/** Langste zijde van een foto die naar de AI gaat (pixels). Groter kost alleen tijd en geld, niet meer detail. */
export const PHOTO_MAX_SIDE = 1568;

/** Is dit bestand een foto (op type of extensie)? */
export function isPhoto(f: File): boolean {
  return f.type.startsWith("image/") || /\.(png|jpe?g|gif|webp|bmp|heic)$/i.test(f.name);
}

/** De nieuwe maat binnen `max`, met dezelfde verhouding (nooit groter maken). */
export function fitSize(w: number, h: number, max = PHOTO_MAX_SIDE): { w: number; h: number } {
  const scale = Math.min(1, max / Math.max(w, h, 1));
  return { w: Math.max(1, Math.round(w * scale)), h: Math.max(1, Math.round(h * scale)) };
}

/**
 * Een foto omzetten naar een verkleinde PNG (B279): de AI-diensten krijgen altijd hetzelfde soort beeld. Alleen in
 * de app zelf; er gaat niets naar buiten. Lukt het lezen niet (bijv. HEIC zonder ondersteuning), dan een eerlijke fout.
 */
export async function photoToPng(f: File): Promise<{ name: string; base64: string }> {
  // Als data-adres inlezen: de beveiligingsregels van de app (CSP img-src 'self' data:) staan geen blob: toe.
  const url = await new Promise<string>((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result));
    r.onerror = () => reject(new Error("Deze foto kan ARNET niet lezen"));
    r.readAsDataURL(f);
  });
  {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      const fail = () => reject(new Error("Deze foto kan ARNET niet lezen; kies een JPG of PNG"));
      const timer = setTimeout(fail, 15_000);
      el.onload = () => {
        clearTimeout(timer);
        resolve(el);
      };
      el.onerror = () => {
        clearTimeout(timer);
        fail();
      };
      el.src = url;
    });
    const { w, h } = fitSize(img.naturalWidth, img.naturalHeight);
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Deze foto kan ARNET niet omzetten");
    ctx.drawImage(img, 0, 0, w, h);
    const data = canvas.toDataURL("image/png");
    const base64 = data.slice(data.indexOf(",") + 1);
    const name = f.name.replace(/\.[^.]+$/, "") + ".png";
    return { name, base64 };
  }
}
