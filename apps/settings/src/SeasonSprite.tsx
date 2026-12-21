import { useEffect, useRef } from "react";
import type { MascotKind } from "./config";
import santa from "../../fx/src/santa_atlas.bin?url";
import fox from "../../fx/src/seasonal_mascot/fox_motion.bin?url";
import cat from "../../fx/src/seasonal_mascot/cat_motion.bin?url";
import penguin from "../../fx/src/seasonal_mascot/penguin_motion.bin?url";
import hedgehog from "../../fx/src/seasonal_mascot/hedgehog_motion.bin?url";
import bee from "../../fx/src/seasonal_mascot/bee_motion.bin?url";
import chameleon from "../../fx/src/seasonal_mascot/chameleon_motion.bin?url";
import ghost from "../../fx/src/seasonal_mascot/ghost_motion.bin?url";
import frog from "../../fx/src/seasonal_mascot/frog_motion.bin?url";

const atlases = { santa, fox, cat, penguin, hedgehog, bee, chameleon, ghost, frog };
const sheets = new Map<string, Promise<ImageData>>();

// Use the same 40×44 RGBA frames as the D3D renderer, without a second
// set of artwork or a per-frame JS timer in the settings window.
function walkSheet(kind: keyof typeof atlases) {
  const cached = sheets.get(kind);
  if (cached) return cached;
  const sheet = fetch(atlases[kind]).then(async (response) => {
    if (!response.ok) throw new Error(response.statusText);
    const pixels = new Uint8ClampedArray(await response.arrayBuffer());
    const atlasWidth = pixels.length / (44 * 4);
    return new ImageData(pixels, atlasWidth, 44);
  });
  sheets.set(kind, sheet);
  return sheet;
}

export function SeasonSprite({ kind, tempo = 100 }: { kind: MascotKind; tempo?: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const frames = kind === "santa" ? 8 : 12;
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas || kind === "none") return;
    let alive = true;
    walkSheet(kind).then((sheet) => {
      if (!alive) return;
      const ctx = canvas.getContext("2d");
      const sequence = kind === "santa" ? [2,3,2,3,2,3,2,3] : Array.from({length: 12}, (_, i) => i % (sheet.width / 40));
      sequence.forEach((frame, i) => ctx?.putImageData(sheet, 40*(i-frame), 0, frame*40, 0, 40, 44));
    }).catch(() => sheets.delete(kind));
    return () => { alive = false; };
  }, [kind]);
  if (kind === "none") return <span aria-hidden="true">○</span>;
  return (
    <span className="season-sprite" aria-hidden="true">
      <canvas ref={ref} width={40 * frames} height={44}
        style={{ width: `${frames * 100}%`, animationTimingFunction: `steps(${frames})`,
          animationDuration: `${frames * 100 / ((kind === "santa" ? 4 : 9) * tempo)}s` }} />
    </span>
  );
}
