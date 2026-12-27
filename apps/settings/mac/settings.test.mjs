// Exercise the macOS binding layer without a webview, disk writes or OS interaction.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import * as jsx from "react/jsx-runtime";
import { transformWithEsbuild } from "vite";

const source = readFileSync(new URL("main.tsx", import.meta.url), "utf8");
const {code} = await transformWithEsbuild(source, "main.tsx", {format:"cjs",jsx:"automatic"});

function* children(node) {
  if (Array.isArray(node)) for (const child of node) yield* children(child);
  else if (node?.props) { yield node; yield* children(node.props.children); }
}

async function fixture(language, save) {
  const values = [], writes = [], queue = {};
  const presets = ["winter","spring","summer","autumn"].map((id,i)=>({
    id, mascot:["santa","cat","frog","fox"][i], intensity:50
  }));
  const dd = {fxEnabled:true, activeSeason:"winter", active:presets[0],
    mascotConfig:{scale:100,speed:100,disabledSkills:["cat.yawn"]}};
  const picker = () => null;
  let component, effect, index;
  const mocks = {
    react: {
      useState(initial) {
        const i = index++;
        if (!(i in values)) values[i] = initial;
        return [values[i], v=>{values[i]=v;}];
      },
      useRef(initial) { if (!("current" in queue)) queue.current=initial; return queue; },
      useEffect(callback) {effect=callback;}
    },
    "react/jsx-runtime":jsx,
    "react-dom/client":{createRoot:()=>({render:node=>{component=node.type;}})},
    "../src/CharacterPicker": {CharacterPicker:picker, useMinute:()=>new Date(2026,6,1).getTime(),
      currentActor:(config,seasonal)=>config.fixedCharacter ?? seasonal},
    "../src/config": {},
    "@tauri-apps/api/core": {invoke:async (command,args)=>{
      if (command==="preferences") return [dd,"bottom",presets];
      if (command==="check_update") return null;
      writes.push({command,args});
      return save?.(command,args);
    }}
  };
  runInNewContext(code,{document:{getElementById:()=>({})},navigator:{language},require:name=>mocks[name]});
  const read = () => {
    index=0;
    const elements=[...children(component())];
    const fields=type=>elements.filter(e=>e.type===type).map(e=>e.props);
    return {select:fields("select"),picker:fields(picker)[0],alert:fields("p")[0],weather:elements.find(e=>e.type?.name==="WeatherSync")?.props};
  };
  read();
  effect();
  await Promise.resolve();
  await Promise.resolve();
  return {read,writes,flush:()=>queue.current};
}

test("Ukrainian dock, season and skill edits persist in order", async ()=>{
  const {read,writes,flush}=await fixture("uk-UA");
  assert.equal(read().picker.language,"uk");
  read().select[0].onChange({target:{value:"right"}});
  read().select[1].onChange({target:{value:"spring"}});
  assert.equal(read().picker.active,"cat");
  read().picker.onChange({previewSkill:"cat.sun",previewAt:123});
  await flush();
  assert.deepEqual(writes.map(x=>x.command),["place_dock","save_fx","save_fx"]);
  assert.equal(writes[0].args.position,"right");
  const latest=writes[2].args.settings;
  assert.equal(latest.activeSeason,"spring");
  assert.equal(latest.mascotConfig.previewAt,123);
  assert.equal(latest.mascotConfig.disabledSkills[0],"cat.yawn");
});

test("weather is opt-in and does not replace the seasonal preset",async()=>{
  const {read,writes,flush}=await fixture("en-US");
  assert.equal(read().weather.enabled,false);
  assert.equal(writes.length,0);
  read().weather.toggle(true);
  await flush();
  assert.equal(writes[0].args.settings.weatherSync,true);
  assert.equal(writes[0].args.settings.active.id,"winter");
  read().weather.toggle(false);
  await flush();
  assert.equal(writes[1].args.settings.weatherSync,false);
});

test("calendar mode uses the local month",async()=>{
  const {read,flush}=await fixture("en-US");
  read().select[1].onChange({target:{value:"auto"}});
  assert.equal(read().picker.active,"frog");
  await flush();
});

test("failed persistence restores actual placement and exposes the error",async()=>{
  const {read,flush}=await fixture("en-US",()=>{throw Error("disk full");});
  read().select[0].onChange({target:{value:"left"}});
  await flush();
  assert.equal(read().select[0].value,"bottom");
  assert.match(read().alert.children,/disk full/);
});
