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
    case "daily": {
      const seed = Math.imul(Math.floor(now / 86400000), 2654435761);
      return actors[((seed ^ (seed >>> 16)) >>> 0) % actors.length];
    }
    case "seasonalMix": {
      if (seasonal === "fox" && new Date(now).getMonth() === 9) return "ghost";
      const others: Partial<Record<MascotKind, MascotKind>> = {santa:"penguin",fox:"hedgehog",cat:"bee",frog:"chameleon"};
      return Math.floor(now / 86400000) % 2 ? others[seasonal] ?? seasonal : seasonal;
    }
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
  const [query, search] = useState("");
  const [filter, setFilter] = useState("all");
  const [candidate, choose] = useState<Actor | null>(null);
  const [preview, show] = useState(0);
  const visible = actors.filter(actor =>
    (filter === "all" || seasons[actor] === filter) &&
    [actor, characterText.uk.names[actor], characterText.en.names[actor]]
      .some(value => value.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  const draft = (candidate && visible.includes(candidate) ? candidate :
    active !== "none" && visible.includes(active) ? active : visible[0]);
  const list = active === "none" ? [] : skills(active);
  const disabled = config.disabledCharacters.includes(active);
  const allowed = list.filter(skill => !config.disabledSkills.includes(active + "." + skill.id));
  const selected = allowed.find(item => item.id === picked) ?? allowed[0];
  return <section className="cast" aria-label={t.title}>
    <div className="cast-top">
      <strong>{t.title}</strong>
      <span className="cast-current" aria-live="polite">{active === "none" ? t.off : t.active + " · " + t.names[active]}</span>
      <select aria-label={t.mode} value={config.characterMode} onChange={event => {
        choose(null); show(0);
        onChange({characterMode:event.target.value as MascotConfig["characterMode"]});
      }}>
        {(["bySeason","seasonalMix","daily","rotate","fixed","off"] as const).map(mode =>
          <option value={mode} key={mode}>{t[mode]}</option>)}
      </select>
    </div>
    <div className="cast-search">
      <input type="search" aria-label={t.search} placeholder={t.search} value={query} onChange={e=>{search(e.target.value);show(0);choose(null);}}/>
      <div className="cast-modes" role="group" aria-label={t.bySeason} data-filter="season">
        {(["all","winter","autumn","spring","summer"] as const).map(s =>
          <button type="button" key={s} aria-pressed={filter === s} onClick={()=>{setFilter(s);show(0);choose(null);}}>{s==="all"?t.all:t.seasons[s]}</button>)}
      </div>
    </div>
    {config.characterMode === "rotate" && <label className="cast-period">{t.period}
      <input type="number" min={1} max={1440} value={config.rotateMinutes}
        onChange={event => onChange({ rotateMinutes: Math.min(1440, Math.max(1, +event.target.value)) })}/>
    </label>}
    <div className="cast-grid" role="group" aria-label={t.fixed}>
      {!visible.length && <span role="status">{t.empty}</span>}
      {visible.map(actor => {
        const current = actor === active;
        return <button type="button" key={actor} data-season={seasons[actor]}
          className={"season-card cast-tile" + (current ? " season-card-active" : "")}
          aria-pressed={draft === actor} aria-current={current} data-picked={candidate === actor}
          onClick={() => {choose(actor);show(0);}}>
          <div className="cast-picture">
            <span>{t.seasons[seasons[actor]]}</span>
            <SeasonSprite kind={actor} tempo={config.speed}/>
            {current && <b>✓ {t.active}</b>}
          </div>
          <div className="cast-copy">
            <strong>{t.names[actor]}</strong>
            <small>{actor === "santa" ? t.santaCount : skills(actor).length + " " + t.skillsCount}</small>
            <span>{t.descriptions[actor]}</span>
          </div>
        </button>;
      })}
    </div>
    {draft && <div className="cast-actions">
      <strong>{t.names[draft]}</strong>
      <button type="button" onClick={()=>show(n=>n+1)}>{t.preview}</button>
      <button type="button" className="cast-apply" onClick={()=>{
        onChange({characterMode:"fixed", fixedCharacter:draft});choose(null);show(0);
      }}>{t.apply}</button>
    </div>}
    {preview > 0 && draft && <div key={preview} className="cast-stage" data-actor={draft}>
      <span className="cast-performer"><SeasonSprite kind={draft} /></span>
      <span>{skills(draft)[draft === "santa" ? 18 : draft==="penguin" ? 5 : draft==="bee"?1:draft==="ghost"?2:draft==="hedgehog"?1:draft==="chameleon"?2:2][language]}</span>
    </div>}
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
