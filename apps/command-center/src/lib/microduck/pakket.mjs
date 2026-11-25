// MicroDucks zonder dubbele gegevens (B286). De 13 eenden delen ruim 90% van hun vormgegevens. In de app
// staat daarom één gedeeld bestand met elk uniek stuk precies één keer, plus per eend een klein bestand dat
// zegt welke stukken waar horen. `herbouw` maakt daaruit weer het oorspronkelijke GLB-bestand, byte voor
// byte gelijk; er verandert dus niets aan hoe een eend eruitziet of beweegt.

const GLB = 0x46546c67;
const JSON_STUK = 0x4e4f534a;
const BIN_STUK = 0x004e4942;

/** De twee delen van een GLB: de beschrijving (tekst) en de gegevens. */
export function splits(glb) {
  const view = new DataView(glb);
  if (glb.byteLength < 28 || view.getUint32(0, true) !== GLB || view.getUint32(4, true) !== 2 || view.getUint32(8, true) !== glb.byteLength) throw Error("Geen geldige GLB 2.0");
  const jsonLen = view.getUint32(12, true);
  if (view.getUint32(16, true) !== JSON_STUK || 20 + jsonLen + 8 > glb.byteLength) throw Error("GLB zonder beschrijving");
  const binLen = view.getUint32(20 + jsonLen, true);
  if (view.getUint32(24 + jsonLen, true) !== BIN_STUK || 28 + jsonLen + binLen !== glb.byteLength) throw Error("GLB moet precies één gegevensdeel hebben");
  return { json: new Uint8Array(glb, 20, jsonLen), bin: new Uint8Array(glb, 28 + jsonLen, binLen) };
}

/**
 * Het oorspronkelijke GLB-bestand opbouwen uit het gedeelde bestand en het pakket van één eend.
 * `pakket`: { json: tekst van de beschrijving, lengte: bytes gegevens, delen: [[naar, van, lengte], ...] }.
 */
export function herbouw(gedeeld, pakket) {
  const bron = new Uint8Array(gedeeld);
  const json = new TextEncoder().encode(pakket.json);
  const lengte = pakket.lengte;
  if (!Number.isInteger(lengte) || lengte < 0 || lengte > 64 * 1024 * 1024 || json.length % 4 !== 0 || lengte % 4 !== 0) throw Error("Ongeldig MicroDuck-pakket");
  const uit = new ArrayBuffer(28 + json.length + lengte);
  const view = new DataView(uit);
  view.setUint32(0, GLB, true);
  view.setUint32(4, 2, true);
  view.setUint32(8, uit.byteLength, true);
  view.setUint32(12, json.length, true);
  view.setUint32(16, JSON_STUK, true);
  new Uint8Array(uit, 20, json.length).set(json);
  view.setUint32(20 + json.length, lengte, true);
  view.setUint32(24 + json.length, BIN_STUK, true);
  const bin = new Uint8Array(uit, 28 + json.length, lengte);
  for (const [naar, van, n] of pakket.delen) {
    if (![naar, van, n].every(Number.isInteger) || naar < 0 || van < 0 || n < 0 || naar + n > lengte || van + n > bron.length) throw Error("MicroDuck-pakket wijst buiten de gegevens");
    bin.set(bron.subarray(van, van + n), naar);
  }
  return uit;
}

/**
 * Meerdere GLB's inpakken: elk uniek stuk gegevens komt één keer in `gedeeld`. `sleutel(bytes)` geeft een
 * vingerafdruk van een stuk (in Node: sha256). Stukken zijn de bufferViews uit de beschrijving; wat daartussen
 * ligt moet leeg zijn (anders stopt het inpakken, zodat er nooit iets stilletjes wegvalt).
 */
export function pak(bestanden, sleutel) {
  const plek = new Map();
  const stukken = [];
  let totaal = 0;
  const pakketten = {};
  for (const [naam, glb] of bestanden) {
    const { json, bin } = splits(glb);
    const tekst = new TextDecoder("utf-8", { fatal: true }).decode(json);
    const views = (JSON.parse(tekst).bufferViews || []).map((v) => [v.byteOffset || 0, v.byteLength]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    const gedekt = new Uint8Array(bin.length);
    const delen = [];
    for (const [begin, n] of views) {
      if (begin + n > bin.length) throw Error(`${naam}: een stuk wijst buiten de gegevens`);
      const bytes = bin.subarray(begin, begin + n);
      const k = sleutel(bytes);
      let van = plek.get(k);
      if (van === undefined) {
        van = totaal;
        plek.set(k, van);
        stukken.push(bytes);
        totaal += n + ((4 - (n % 4)) % 4);
      }
      delen.push([begin, van, n]);
      gedekt.fill(1, begin, begin + n);
    }
    for (let i = 0; i < bin.length; i++) if (!gedekt[i] && bin[i] !== 0) throw Error(`${naam}: gegevens buiten de beschreven stukken op byte ${i}`);
    pakketten[naam] = { json: tekst, lengte: bin.length, delen };
  }
  const gedeeld = new Uint8Array(totaal);
  let p = 0;
  for (const s of stukken) {
    gedeeld.set(s, p);
    p += s.length + ((4 - (s.length % 4)) % 4);
  }
  return { gedeeld, pakketten };
}
