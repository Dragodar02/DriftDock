import { useEffect, useState } from "react";
import type { MascotKind, MascotConfig } from "./config";
import { characterText } from "./i18n";
import { SeasonSprite } from "./SeasonSprite";
import catalogue from "./season-skills.json";

type Actor = Exclude<MascotKind, "none">;
const seasons = { santa: "winter", fox: "autumn", cat: "spring", penguin: "winter", hedgehog: "autumn", bee: "spring", chameleon: "summer", ghost: "autumn", frog: "summer" } as const;
const actors = Object.keys(seasons) as Actor[];
export function currentActor(config: MascotConfig, seasonal: MascotKind, now: number): MascotKind {
  switch (config.characterMode) {
    case "off": return "none";
    case "fixed": return config.fixedCharacter;
    case "rotate": return actors[Math.floor(now / (60000 * Math.max(1, Math.min(config.rotateMinutes, 1440)))) % actors.length];
    default: return seasonal;
  }
}

export function useMinute() {
  const [minute, setMinute] = useState(Date.now);
  useEffect(() => {
    const id = setTimeout(() => setMinute(Date.now()), 60010 - Date.now() % 60000);
    return () => clearTimeout(id);
  }, [minute]);
  return minute;
}
function skills(actor: Actor) {
  return ["fox","cat","frog"].includes(actor) ? [...catalogue.common, ...catalogue[actor]] : catalogue[actor];
}
function toggle<T>(values: T[], id: T) {
  return values.includes(id) ? values.filter(item => item !== id) : [...values, id];
}
type Props = {
  language: "uk" | "en";
  config: MascotConfig;
  active: MascotKind;
  enabled: boolean;
  onChange: (patch: Partial<MascotConfig>) => void;
};

export function CharacterPicker({ language, config, active, enabled, onChange }: Props) {
  const t = characterText[language];
  const [picked, setPicked] = useState("");
  const list = active === "none" ? [] : skills(active);
  const disabled = config.disabledCharacters.includes(active);
  const allowed = list.filter(skill => !config.disabledSkills.includes(active + "." + skill.id));
  const selected = allowed.find(item => item.id === picked) ?? allowed[0];
  return <section className="cast" aria-label={t.title}>
    <div className="cast-top">
      <strong>{t.title}</strong>
      <div className="cast-modes" role="group" aria-label={t.title}>
        {(["bySeason", "rotate", "off"] as const).map(mode =>
          <button type="button" key={mode} aria-pressed={config.characterMode === mode}
            onClick={() => onChange({ characterMode: mode })}>{t[mode]}</button>)}
      </div>
    </div>
    {config.characterMode === "rotate" && <label className="cast-period">{t.period}
      <input type="number" min={1} max={1440} value={config.rotateMinutes}
        onChange={event => onChange({ rotateMinutes: Math.min(1440, Math.max(1, +event.target.value)) })}/>
    </label>}
    <div className="cast-grid" role="group" aria-label={t.fixed}>
      {actors.map(actor => {
        const current = actor === active;
        return <button type="button" key={actor} data-season={seasons[actor]}
          className={"season-card cast-tile" + (current ? " season-card-active" : "")}
          aria-pressed={current}
          onClick={() => onChange({ characterMode: "fixed", fixedCharacter: actor })}>
          <div className="cast-picture">
            <span>{t.seasons[seasons[actor]]}</span>
            <SeasonSprite kind={actor} tempo={config.speed}/>
            {current && <b>✓ {t.active}</b>}
          </div>
          <div className="cast-copy">
            <strong>{t.names[actor]}</strong>
            <small>{actor === "santa" ? t.santaCount : skills(actor).length + " " + t.count}</small>
            <span>{t.descriptions[actor]}</span>
          </div>
        </button>;
      })}
    </div>
    {active !== "none" && <>
      <label className="cast-enable">
        <input type="checkbox" checked={!disabled}
          onChange={() => onChange({ disabledCharacters: toggle(config.disabledCharacters, active) })} />
        {t.skills} · {t.names[active]}
      </label>
      {!disabled && <>
        <div className="cast-play">
          <select aria-label={t.skills} value={selected?.id ?? ""} disabled={!selected} onChange={e => setPicked(e.target.value)}>
            {allowed.map(s => <option value={s.id} key={s.id}>{s[language]}</option>)}
          </select>
          <button type="button" disabled={!selected || !enabled}
            onClick={() => onChange({ previewSkill: active + "." + selected.id, previewAt: Date.now() })}>
            {enabled ? t.run : t.paused}
          </button>
        </div>
        <details key={active}><summary>{t.skills} · {allowed.length}/{list.length}</summary>
          <div className="cast-list">{list.map(s => {
            const id = active + "." + s.id;
            return <label key={id}><input type="checkbox" checked={!config.disabledSkills.includes(id)}
              onChange={() => onChange({ disabledSkills: toggle(config.disabledSkills, id) })}/>
              {s[language]}</label>;
          })}</div>
        </details>
      </>}
    </>}
  </section>;
}
