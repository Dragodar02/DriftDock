import { useEffect, useRef } from "react";
import type { MascotKind } from "./config";
import santa from "../../fx/src/santa_atlas.bin?url";
import fox from "../../fx/src/fox_atlas.bin?url";
import cat from "../../fx/src/cat_atlas.bin?url";
import penguin from "../../fx/src/penguin_atlas.bin?url";
import hedgehog from "../../fx/src/hedgehog_atlas.bin?url";
import bee from "../../fx/src/bee_atlas.bin?url";
import chameleon from "../../fx/src/chameleon_atlas.bin?url";
import ghost from "../../fx/src/ghost_atlas.bin?url";
import frog from "../../fx/src/frog_atlas.bin?url";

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
    const atlasWidth = kind === "santa" ? 640 : 320;
    return new ImageData(pixels, atlasWidth, 44);
  });
  sheets.set(kind, sheet);
  return sheet;
}

export function SeasonSprite({ kind, tempo = 100 }: { kind: MascotKind; tempo?: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const frames = kind === "santa" ? 2 : 4;
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas || kind === "none") return;
    let alive = true;
    walkSheet(kind).then((sheet) => {
      if (alive) canvas.getContext("2d")?.putImageData(sheet, kind === "santa" ? -80 : 0, 0);
    }).catch(() => sheets.delete(kind));
    return () => { alive = false; };
  }, [kind]);
  if (kind === "none") return <span aria-hidden="true">○</span>;
  return (
    <span className="season-sprite" aria-hidden="true">
      <canvas ref={ref} width={40 * frames} height={44}
        style={{ width: `${frames * 100}%`, animationTimingFunction: `steps(${frames})`,
          animationDuration: `${frames * 100 / (6.5 * tempo)}s` }} />
    </span>
  );
}
