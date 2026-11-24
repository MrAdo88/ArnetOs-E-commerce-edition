// Typen voor pakket.mjs.
export interface DuckPakket {
  json: string;
  lengte: number;
  delen: [number, number, number][];
}
export function splits(glb: ArrayBuffer): { json: Uint8Array; bin: Uint8Array };
export function herbouw(gedeeld: ArrayBuffer, pakket: DuckPakket): ArrayBuffer;
export function pak(bestanden: [string, ArrayBuffer][], sleutel: (bytes: Uint8Array) => string): { gedeeld: Uint8Array; pakketten: Record<string, DuckPakket> };
