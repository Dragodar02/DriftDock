import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { CharacterPicker, currentActor, useMinute } from "../src/CharacterPicker";
import { defaultMascotConfig, type WeatherCity, type DockPosition, type DriftDockSettings, type SeasonPreset } from "../src/config";
import "../src/character-picker.css";
import "./style.css";

type Preferences = [DriftDockSettings, DockPosition, SeasonPreset[]];
type Release = {tag: string; version: string};
const uk = navigator.language.startsWith("uk");
const labels = uk ? ["Зима","Весна","Літо","Осінь"] : ["Winter","Spring","Summer","Autumn"];
const seasons = ["winter","spring","summer","autumn"];
const positions: DockPosition[] = ["left","bottom","right"];

type Weather = { city: WeatherCity | null; celsius: number | null; stale: boolean; failed: boolean };

function WeatherSync({enabled, toggle}: {enabled:boolean; toggle:(value:boolean)=>void}) {
  const [status, show] = useState<Weather>();
  const [query, type] = useState("");
  const [cities, list] = useState<WeatherCity[]>([]);
  const [busy, wait] = useState(false);
  const [message, notify] = useState("");
  const generation = useRef(0);
  useEffect(()=>{
    let live=true;
    const refresh=async()=>{
      const id=generation.current;
      try {
        const value=await invoke<Weather>("weather_status");
        if(live && id===generation.current) show(value);
      } catch { if(live) notify(uk?"Погода недоступна":"Weather unavailable"); }
    };
    void refresh();
    const timer=window.setInterval(refresh,10000);
    return ()=>{live=false; window.clearInterval(timer);};
  },[enabled]);
  async function search() {
    if (busy || query.trim().length<2) return;
    wait(true); list([]); notify("");
    try {
      const hits=await invoke<WeatherCity[]>("search_weather_cities",{query:query.trim(),language:uk?"uk":"en"});
      list(hits);
      if(!hits.length) notify(uk?"Місто не знайдено":"No cities found");
    } catch { notify(uk?"Пошук недоступний":"City search unavailable"); }
    finally {wait(false);}
  }
  async function choose(city:WeatherCity) {
    generation.current++;
    wait(true); notify("");
    try {
      await invoke("set_weather_city",{city});
      generation.current++;
      show({city,celsius:null,stale:false,failed:false});
      list([]); type("");
    } catch {notify(uk?"Не вдалося зберегти місто":"Could not save city");}
    finally {wait(false);}
  }
  return <section className="weather">
    <label><input type="checkbox" checked={enabled} disabled={!status?.city && !enabled}
      onChange={e=>toggle(e.target.checked)}/>{uk?"Синхронізація погоди":"Weather Sync"}</label>
    <output>{status?.city?.label ?? (uk?"Виберіть місто":"Choose a city")}
      {enabled && status?.city && (status.celsius != null
        ? ` · ${Math.round(status.celsius)} °C${status.stale?" *":""}`
        : status.failed ? (uk?" · сезонні опади":" · seasonal fallback") : " …")}
    </output>
    <form onSubmit={e=>{ e.preventDefault(); void search(); }}>
      <input type="search" aria-label={uk?"Місто":"City"} placeholder={uk?"Назва міста":"City name"}
        value={query} disabled={busy} maxLength={100} onChange={e=>{type(e.target.value);list([]);notify("");}}/>
      <button disabled={busy || query.trim().length<2}>{uk?"Знайти":"Find city"}</button>
    </form>
    {cities.map((city,i)=><button key={i} disabled={busy} onClick={()=>choose(city)}>{city.label}</button>)}
    {message && <span role="status">{message}</span>}
    <small>{uk?"Назва надсилається під час пошуку, приблизні координати — після ввімкнення синхронізації. * Збережені дані.":"Search sends the city name. Sync sends approximate coordinates when enabled. * Cached data."} · Open-Meteo (CC BY 4.0)</small>
  </section>;
}

function Settings() {
  const [prefs, setPrefs] = useState<Preferences>();
  const [error, fail] = useState("");
  const [update, notice] = useState<Release | null>(null);
  const writes = useRef(Promise.resolve());
  const now = useMinute();
  // Keep the UI responsive while preserving slider and picker edit order across IPC.
  const persist = (command: string, args: Record<string, unknown>) => {
    const next = writes.current.then(() => invoke<void>(command, args)).catch(async e => {
      fail(String(e));
      try {
        const saved = await invoke<Preferences>("preferences");
        if (writes.current === next) setPrefs(saved);
      } catch (readError) { fail(String(readError)); }
    });
    writes.current = next;
  };
  useEffect(() => {
    invoke<Preferences>("preferences").then(setPrefs).catch(e => fail(String(e)));
    invoke<Release | null>("check_update").then(notice).catch(e => fail(String(e)));
  }, []);
  if (!prefs) return <p role="status">{error || "DriftDock…"}</p>;
  const [dd, edge, presets] = prefs;
  const config = dd.mascotConfig ?? defaultMascotConfig;
  const season = dd.autoSeason ? seasons[Math.floor(((new Date(now).getMonth()+1)%12)/3)] : dd.activeSeason;
  const selected = presets.find(p => p.id === season) ?? dd.active;
  const save = (patch: Partial<DriftDockSettings>) => {
    const settings = {...dd, language: uk ? "uk" : "en", ...patch};
    setPrefs([settings, edge, presets]);
    fail("");
    persist("save_fx", {settings});
  };
  return <>
    <header><h1>DriftDock</h1>
      {update && <button onClick={()=>invoke("open_release_notes",{tag:update.tag}).catch(e=>fail(String(e)))}>
        {uk ? "Новий випуск" : "New release"} · {update.version}</button>}
      <label><input type="checkbox" checked={dd.fxEnabled} onChange={e=>save({fxEnabled:e.target.checked})}/>
        {uk ? "Ефекти й персонажі" : "Effects and companions"}</label>
    </header>
    {error && <p role="alert">{error}</p>}
    <section className="controls">
      <label>{uk ? "Позиція дока" : "Dock position"}
        <select value={edge} onChange={e=>{
          const position = e.target.value as DockPosition;
          setPrefs([dd,position,presets]);
          persist("place_dock",{position});
        }}>{positions.map((p,i)=><option key={p} value={p}>{(uk ? ["Ліворуч","Унизу","Праворуч"] : ["Left","Bottom","Right"])[i]}</option>)}</select>
      </label>
      <label>{uk ? "Сезон" : "Season"}
        <select value={dd.autoSeason ? "auto" : season} onChange={e=>{
          const active=presets.find(p=>p.id===e.target.value);
          save(active ? {active,activeSeason:active.id,autoSeason:false} : {autoSeason:true});
        }}>
          <option value="auto">{uk ? "За календарем" : "Calendar"} · {labels[Math.floor(((new Date(now).getMonth()+1)%12)/3)]}</option>
          {seasons.map((s,i)=><option key={s} value={s}>{labels[i]}</option>)}
        </select>
      </label>
      <label><input type="checkbox" checked={dd.primaryMonitorOnly} onChange={e=>save({primaryMonitorOnly:e.target.checked})}/>
        {uk ? "FX лише на основному екрані" : "FX on primary display only"}</label>
      <label>{uk ? "Опади" : "Precipitation"}
        <input type="range" min="0" max="100" step="5" disabled={dd.autoSeason} value={dd.autoSeason ? selected.intensity : dd.active.intensity}
          onChange={e=>save({active:{...dd.active,intensity:Number(e.target.value)}})}/></label>
      {(["garland","aurora"] as const).map(key=><label key={key}>
        <input type="checkbox" disabled={dd.autoSeason} checked={(dd.autoSeason ? selected : dd.active)[key]}
          onChange={e=>save({active:{...dd.active,[key]:e.target.checked}})}/>
        {key==="garland" ? (uk?"Гірлянда":"Fairy lights") : (uk?"Сяйво та світлячки":"Aurora and fireflies")}
      </label>)}
      <label><input type="checkbox" checked={config.magicAura}
        onChange={e=>save({mascotConfig:{...config,magicAura:e.target.checked}})}/>
        {uk?"Аура персонажа":"Companion aura"}</label>
      {(["scale","speed"] as const).map(key=><label key={key}>
        {key==="speed" ? (uk?"Темп":"Speed") : (uk?"Розмір":"Size")} · {config[key]}%
        <input type="range" min={key==="speed"?50:65} max={key==="speed"?160:150} step="5"
          value={config[key]} onChange={e=>save({mascotConfig:{...config,[key]:Number(e.target.value)}})}/>
      </label>)}
    </section>
    <WeatherSync enabled={!!dd.weatherSync} toggle={weatherSync=>save({weatherSync})}/>
    <CharacterPicker config={config} active={currentActor(config,selected.mascot,now)} language={uk?"uk":"en"}
      enabled={dd.fxEnabled} onChange={patch=>save({mascotConfig:{...config,...patch}})}/>
  </>;
}
createRoot(document.getElementById("root")!).render(<Settings/>);
