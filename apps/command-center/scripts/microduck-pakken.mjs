// De MicroDuck-modellen inpakken voor de app (B286): node scripts/microduck-pakken.mjs
// Bron: modellen/microduck/<agent>.glb (wordt niet meegeleverd). Uitvoer: public/agents/microduck/gedeeld.bin
// en <agent>.duck.json. Draai dit opnieuw als een model verandert; de test bewaakt dat de uitvoer bij de bron hoort.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { pak } from "../src/lib/microduck/pakket.mjs";

const hier = dirname(fileURLToPath(import.meta.url));
const bron = join(hier, "../modellen/microduck");
const doel = join(hier, "../public/agents/microduck");
const namen = readdirSync(bron).filter((f) => f.endsWith(".glb")).sort();
const bestanden = namen.map((f) => {
  const b = readFileSync(join(bron, f));
  return [f.replace(/\.glb$/, ""), b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)];
});
const { gedeeld, pakketten } = pak(bestanden, (bytes) => createHash("sha256").update(bytes).digest("hex"));
writeFileSync(join(doel, "gedeeld.bin"), gedeeld);
for (const [naam, pakket] of Object.entries(pakketten)) writeFileSync(join(doel, `${naam}.duck.json`), JSON.stringify(pakket));
const voor = bestanden.reduce((n, [, b]) => n + b.byteLength, 0);
const na = gedeeld.length + Object.values(pakketten).reduce((n, p) => n + JSON.stringify(p).length, 0);
console.log(`${namen.length} modellen: ${(voor / 1048576).toFixed(1)} MiB → ${(na / 1048576).toFixed(1)} MiB`);
