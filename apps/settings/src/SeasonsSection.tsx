import { useCallback, useEffect, useRef, useState } from "react";
import {
  type Appearance,
  type AuraStyle,
  type MascotConfig,
  defaultMascotConfig,
  seasonThemeFor,
  type AutopilotConfig,
  type DriftDockSettings,
  type MascotKind,
  type ParticleMode,
  type SeasonPreset,
  type SeasonsState,
  applySeasonPreset,
  deleteCustomSeasonPreset,
  exportCustomSeasonJson,
  importCustomSeasonJson,
  loadDriftDockSettings,
  logError,
  saveCustomSeasonPreset,
  saveDriftDockSettings,
} from "./config";
import { Card, Row, Select, Slider, SubRow, Toggle } from "./controls";
import { SeasonSprite } from "./SeasonSprite";
import { characterText, textsFor, type Texts } from "./i18n";
import { CharacterPicker, currentActor, useMinute } from "./CharacterPicker";

interface SeasonsSectionProps {
  t: Texts;
  onDockConfigSynced: () => void;
  flushRef: React.RefObject<(() => Promise<boolean>) | null>;
  onSeasonVisualChange?: (seasonId: string) => void;
}

const SEASON_VISUALS: Record<
  string,
  { gradient: string; accent: string; badge: string }
> = {
  winter: {
    gradient: "linear-gradient(135deg, #0b192c 0%, #163a5f 55%, #38bdf8 100%)",
    accent: "#7DD3FC",
    badge: "❄",
  },
  autumn: {
    gradient: "linear-gradient(135deg, #2c1409 0%, #7c2d12 55%, #f59e0b 100%)",
    accent: "#F59E0B",
    badge: "🍂",
  },
  spring: {
    gradient: "linear-gradient(135deg, #2d142c 0%, #831843 55%, #f9a8d4 100%)",
    accent: "#F9A8D4",
    badge: "🌸",
  },
  summer: {
    gradient: "linear-gradient(135deg, #082f49 0%, #0369a1 55%, #38bdf8 100%)",
    accent: "#38BDF8",
    badge: "🌧",
  },
  off: {
    gradient: "linear-gradient(135deg, #1f242d 0%, #374151 100%)",
    accent: "#94A3B8",
    badge: "○",
  },
};

const TINT_PRESETS = [
  "#7DD3FC",
  "#38BDF8",
  "#818CF8",
  "#F59E0B",
  "#F9A8D4",
  "#34D399",
  "#F87171",
  "#E2E8F0",
] as const;

const SAVE_DELAY_MS = 160;

function parseProcessList(text: string): string[] {
  return text
    .split(/[,\n;]+/)
    .map((item) => item.trim().replace(/\.exe$/i, ""))
    .filter((item, index, list) => item.length > 0 && list.indexOf(item) === index);
}

function seasonLabel(t: Texts, preset: SeasonPreset): string {
  switch (preset.id) {
    case "winter":
      return t.seasonsPresetWinter;
    case "autumn":
      return t.seasonsPresetAutumn;
    case "spring":
      return t.seasonsPresetSpring;
    case "summer":
      return t.seasonsPresetSummer;
    case "off":
      return t.seasonsPresetOff;
    default:
      return preset.name;
  }
}

function seasonDetail(t: Texts, preset: SeasonPreset): string {
  switch (preset.id) {
    case "winter":
      return t.seasonsPresetWinterDetail;
    case "autumn":
      return t.seasonsPresetAutumnDetail;
    case "spring":
      return t.seasonsPresetSpringDetail;
    case "summer":
      return t.seasonsPresetSummerDetail;
    case "off":
      return t.seasonsPresetOffDetail;
    default:
      return preset.iconTint || preset.particleMode;
  }
}

export function SeasonsSection({ t, onDockConfigSynced, onSeasonVisualChange, flushRef }: SeasonsSectionProps) {
  const [state, setState] = useState<SeasonsState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const minute = useMinute();
  const [gamesText, setGamesText] = useState("");
  const [renderText, setRenderText] = useState("");
  const [presetName, setPresetName] = useState("");
  const [notice, setNotice] = useState<string>("");
  const [importOpen, setImportOpen] = useState(false);
  const [importText, setImportText] = useState("");
  const [importError, setImportError] = useState(false);

  const latest = useRef<DriftDockSettings | null>(null);
  const writes = useRef(Promise.resolve(true));
  const synced = useRef(onDockConfigSynced);
  synced.current = onDockConfigSynced;
  const [switching, setSwitching] = useState(false);
  const presetRequests = useRef(0);
  const previousSeason = useRef<string | null>(null);
  const pendingTimer = useRef<number | undefined>(undefined);
  const pendingPayload = useRef<{
    settings: DriftDockSettings;
    syncDock: boolean;
  } | null>(null);

  const applyLoaded = useCallback((loaded: SeasonsState) => {
    if (loaded.settings.activeSeason !== "off") previousSeason.current = loaded.settings.activeSeason;
    latest.current = loaded.settings;
    setState(loaded);
    setGamesText(loaded.settings.autopilot.games.join(", "));
    setRenderText(loaded.settings.autopilot.renderApps.join(", "));
    onSeasonVisualChange?.(seasonThemeFor(loaded.settings));
    setError(null);
  }, [onSeasonVisualChange]);

  // Serialize native writes. A slow response must never rewind a moving
  // slider, or replace a new season with the preceding one.
  const flushDriftSave = useCallback(() => {
    window.clearTimeout(pendingTimer.current);
    pendingTimer.current = undefined;
    const job = pendingPayload.current;
    if (!job) return writes.current;
    pendingPayload.current = null;
    writes.current = writes.current.then(async () => {
      try {
        const saved = await saveDriftDockSettings(job.settings, job.syncDock);
        if (latest.current === job.settings) {
          latest.current = saved.settings;
          setState(saved);
          onSeasonVisualChange?.(seasonThemeFor(saved.settings));
          setError(null);
        }
        if (job.syncDock) synced.current();
        return true;
      } catch (err) {
        logError("save DriftDock settings")(err);
        if (latest.current === job.settings) pendingPayload.current = job;
        setError(String(err));
        return false;
      }
    });
    return writes.current;
  }, [onSeasonVisualChange]);

  useEffect(() => {
    let alive = true;
    const read = async () => {
      if (!await flushDriftSave() || !alive) return;
      const before = latest.current;
      try {
        const loaded = await loadDriftDockSettings();
        if (alive && before === latest.current) applyLoaded(loaded);
      } catch (err) {
        logError("load DriftDock settings")(err);
        if (alive) setError(String(err));
      }
    };
    flushRef.current = flushDriftSave;
    void read();
    window.addEventListener("focus", read);
    return () => {
      alive = false;
      window.removeEventListener("focus", read);
      void flushDriftSave();
      flushRef.current = null;
    };
  }, [applyLoaded, flushDriftSave, flushRef]);

  const updateSettings = useCallback(
    (updater: (current: DriftDockSettings) => DriftDockSettings, syncDock = false, immediate = false) => {
      if (!latest.current || switching) return;
      const settings = updater(latest.current);
      latest.current = settings;
      pendingPayload.current = { settings, syncDock: syncDock || Boolean(pendingPayload.current?.syncDock) };
      setState((cur) => cur && { ...cur, settings });
      if (immediate) void flushDriftSave();
      else if (pendingTimer.current === undefined) {
        pendingTimer.current = window.setTimeout(flushDriftSave, SAVE_DELAY_MS);
      }
    },
    [flushDriftSave, switching],
  );

  const updateActive = useCallback(
    (patch: Partial<SeasonPreset>, syncDock = false, immediate = false) => {
      updateSettings(
        (cur) => ({
          ...cur,
          active: { ...cur.active, ...patch },
        }),
        syncDock,
        immediate,
      );
    },
    [updateSettings],
  );

  const updateAutopilot = useCallback(
    (patch: Partial<AutopilotConfig>, immediate = false) => {
      updateSettings(
        (cur) => ({
          ...cur,
          autopilot: { ...cur.autopilot, ...patch },
        }),
        false,
        immediate,
      );
    },
    [updateSettings],
  );

  const runPreset = useCallback((operation: () => Promise<SeasonsState>, done?: () => void, failed?: () => void) => {
    presetRequests.current++;
    setSwitching(true);
    setNotice("");
    writes.current = flushDriftSave().then(async (ok) => {
      try {
        if (!ok) return false;
        const saved = await operation();
        if (presetRequests.current === 1) applyLoaded(saved);
        synced.current();
        done?.();
      } catch (err) {
        if (failed) failed();
        else setError(String(err));
      } finally {
        if (--presetRequests.current === 0) setSwitching(false);
      }
      return true;
    });
  }, [applyLoaded, flushDriftSave]);

  const choosePreset = (id: string) => runPreset(() => applySeasonPreset(id));

  const handleSaveCustom = useCallback(() => {
    if (!state) return;
    const trimmed = presetName.trim();
    if (!trimmed) return;
    const custom: SeasonPreset = {
      ...state.settings.active,
      id: trimmed.toLowerCase().replace(/[^a-z0-9_-]+/g, "-"),
      name: trimmed,
    };
    runPreset(() => saveCustomSeasonPreset(custom), () => {
      setPresetName("");
      setNotice(t.seasonsSavedNotice);
    });
  }, [runPreset, presetName, state, t.seasonsSavedNotice]);

  const handleDeleteCustom = (id: string) => runPreset(() => deleteCustomSeasonPreset(id));

  const handleExportJson = useCallback(() => {
    if (!state) return;
    exportCustomSeasonJson(state.settings.active)
      .then((json) => navigator.clipboard.writeText(json))
      .then(() => setNotice(t.seasonsExportCopied))
      .catch((err) => {
        logError("export season json")(err);
        setError(String(err));
      });
  }, [state, t.seasonsExportCopied]);

  const handleImportJson = useCallback(() => {
    setImportError(false);
    setNotice("");
    runPreset(() => importCustomSeasonJson(importText), () => {
      setImportText("");
      setImportOpen(false);
      setNotice(t.seasonsImportDone);
    }, () => setImportError(true));
  }, [runPreset, importText, t.seasonsImportDone]);

  if (!state) {
    return (
      <Card>
        <p className="card-note row-hint">{error ?? t.seasonsLoading}</p>
      </Card>
    );
  }

  const { settings, builtins, customPresets, cursorsAvailable } = state;
  const active = settings.active;
  const autopilot = settings.autopilot;
  const tuning = { ...defaultMascotConfig, ...settings.mascotConfig };
  const updateMascot = (patch: Partial<MascotConfig>, immediate = true) => updateSettings(
    (cur) => ({ ...cur, mascotConfig: { ...defaultMascotConfig, ...cur.mascotConfig, ...patch } }), false, immediate,
  );
  const actor = currentActor(tuning, active.mascot, minute);
  const hasMascot = actor !== "none";
  const toggleFx = (enabled: boolean) => {
    // Resume the selected season, including mascot-only configurations.
    // The Off preset has no effects to restart, so restore the last selection.
    if (enabled && active.particleMode === "none" && !hasMascot && !active.garland && !active.aurora && !active.countdown) {
      const last = previousSeason.current;
      const available = [...builtins, ...customPresets].some((p) => p.id === last);
      const month = new Date().getMonth();
      const calendar = ["winter", "spring", "summer", "autumn"][Math.floor(((month + 1) % 12) / 3)];
      choosePreset(last && available ? last : calendar);
      return;
    }
    updateSettings((cur) => ({ ...cur, fxEnabled: enabled }), false, true);
  };
  const particles = settings.fxEnabled && active.intensity > 0 ? active.particleMode : "none";
  const auraOptions = [
    { value: "holiday", label: t.auraHoliday },
    { value: "frost", label: t.auraFrost },
    { value: "gold", label: t.auraGold },
    { value: "aurora", label: t.auraAurora },
    { value: "sakura", label: t.auraSakura },
  ] as const;

  const modeOptions: readonly { value: ParticleMode; label: string }[] = [
    { value: "snow", label: t.seasonsModeSnow },
    { value: "autumn", label: t.seasonsModeAutumn },
    { value: "blossom", label: t.seasonsModeBlossom },
    { value: "rain", label: t.seasonsModeRain },
    { value: "none", label: t.seasonsModeNone },
  ];

  const mascotOptions: readonly { value: MascotKind; label: string }[] = [
    { value: "santa", label: t.seasonsMascotSanta },
    { value: "fox", label: t.seasonsMascotFox },
    { value: "cat", label: t.seasonsMascotCat },
    { value: "frog", label: t.seasonsMascotFrog },
    { value: "none", label: t.seasonsMascotNone },
  ];

  const materialOptions: readonly { value: Appearance; label: string }[] = [
    { value: "liquidGlass", label: t.themeLiquidGlass },
    { value: "frosted", label: t.themeFrosted },
    { value: "clear", label: t.themeClear },
    { value: "dark", label: t.themeDark },
    { value: "light", label: t.themeLight },
    { value: "auto", label: t.themeAuto },
  ];

  const activeVisual = SEASON_VISUALS[seasonThemeFor(settings)];
  const activeMascotLabel = mascotOptions.find((m) => m.value === actor)?.label ??
    (actor === "none" ? t.seasonsMascotNone : characterText[t === textsFor("uk") ? "uk" : "en"].names[actor]);

  return (
    <>
      <section
        className="season-hero"
        style={{
          "--hero-bg": activeVisual.gradient,
          "--hero-accent": activeVisual.accent,
        } as React.CSSProperties}
      >
        <div className="season-hero-particles" data-mode={particles} key={particles} aria-hidden="true">
          <i /><i /><i /><i /><i /><i />
        </div>
        <div className="season-hero-content">
          <span className="season-hero-emblem" data-live={settings.fxEnabled} aria-hidden="true">
            {hasMascot ? <SeasonSprite kind={actor} tempo={tuning.speed} /> : activeVisual.badge}
          </span>
          <div className="season-hero-text">
            <strong>{seasonLabel(t, active)}</strong>
            <span>{activeMascotLabel}{particles !== "none" && ` · ${active.intensity}%`}</span>
          </div>
          <div className="season-hero-pills">
            <button
              type="button"
              aria-pressed={settings.fxEnabled}
              className={settings.fxEnabled ? "hero-pill hero-pill-on" : "hero-pill"}
              onClick={() => toggleFx(!settings.fxEnabled)}
            >
              {settings.fxEnabled ? t.seasonsHeroFxOn : t.seasonsHeroFxOff}
            </button>
            <button
              type="button"
              aria-pressed={settings.showInScreenshots}
              className={settings.showInScreenshots ? "hero-pill hero-pill-on" : "hero-pill"}
              onClick={() => updateSettings((cur) => ({ ...cur, showInScreenshots: !cur.showInScreenshots }), false, true)}
            >
              {t.seasonsHeroScreenshots}
            </button>
          </div>
        </div>
      </section>

      <Card title={t.seasonsPresetsTitle}>
        <p className="card-note row-hint">{t.seasonsSubtitle}</p>
        <div className="season-grid" role="radiogroup" aria-label={t.seasonsPresetsTitle}>
          {builtins.map((preset) => {
            const visual = SEASON_VISUALS[preset.id] ?? SEASON_VISUALS.off;
            const selected = settings.activeSeason.toLowerCase() === preset.id;
            return (
              <button
                key={preset.id}
                type="button"
                role="radio"
                aria-checked={selected}
                title={seasonDetail(t, preset)}
                className={selected ? "season-card season-card-active" : "season-card"}
                style={{ "--season-accent": visual.accent } as React.CSSProperties}
                onClick={() => choosePreset(preset.id)}
              >
                <span className="season-banner" style={{ background: visual.gradient }}>
                  <SeasonSprite kind={preset.mascot} />
                </span>
                <span className="season-card-meta">
                  <strong>{seasonLabel(t, preset)}</strong>
                  <span>{seasonDetail(t, preset)}</span>
                </span>
              </button>
            );
          })}
        </div>

        <Row label={t.seasonsAutoSeason} hint={t.seasonsAutoSeasonHint}>
          <Toggle
            label={t.seasonsAutoSeason}
            checked={settings.autoSeason}
            onChange={(autoSeason) =>
              updateSettings((cur) => ({ ...cur, autoSeason }), autoSeason, true)
            }
          />
        </Row>

        <Row label={t.seasonsWeatherSync} hint={t.seasonsWeatherSyncHint}>
          <Toggle
            label={t.seasonsWeatherSync}
            checked={settings.weatherSync}
            onChange={(weatherSync) =>
              updateSettings((cur) => ({ ...cur, weatherSync }), false, true)
            }
          />
        </Row>

        <Row label={t.seasonsPauseHotkey} hint={t.seasonsPauseHotkeyHint}>
          <Toggle
            label={t.seasonsPauseHotkey}
            checked={settings.pauseHotkeyEnabled}
            onChange={(pauseHotkeyEnabled) =>
              updateSettings((cur) => ({ ...cur, pauseHotkeyEnabled }), false, true)
            }
          />
        </Row>

        <Row label={t.seasonsCustomPresets} hint={customPresets.length === 0 ? t.seasonsCustomEmpty : undefined} stacked>
          {customPresets.length > 0 ? (
            <div className="custom-preset-list">
              {customPresets.map((preset) => {
                const selected = settings.activeSeason.toLowerCase() === preset.id.toLowerCase();
                return (
                  <div key={preset.id} className={selected ? "custom-preset-chip custom-preset-active" : "custom-preset-chip"}>
                    <span
                      className="custom-preset-dot"
                      style={{ background: preset.iconTint || "#38bdf8" }}
                      aria-hidden="true"
                    />
                    <span className="custom-preset-name">{preset.name}</span>
                    <button type="button" className="push" onClick={() => choosePreset(preset.id)}>
                      {t.seasonsCustomApply}
                    </button>
                    <button type="button" className="push push-danger" onClick={() => handleDeleteCustom(preset.id)}>
                      {t.seasonsCustomDelete}
                    </button>
                  </div>
                );
              })}
            </div>
          ) : null}
        </Row>
      </Card>

      <Card title={t.seasonsGroupParticles}>
        <Row label={t.seasonsFxEnabled} hint={t.seasonsFxEnabledHint}>
          <Toggle
            label={t.seasonsFxEnabled}
            checked={settings.fxEnabled}
            onChange={toggleFx}
          />
        </Row>

        <SubRow label={t.seasonsParticleMode} open={settings.fxEnabled}>
          <Select<ParticleMode>
            label={t.seasonsParticleMode}
            value={active.particleMode}
            options={modeOptions}
            onChange={(particleMode) => updateActive({ particleMode }, false, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsIntensity} hint={t.seasonsIntensityHint} open={settings.fxEnabled && active.particleMode !== "none"}>
          <Slider
            label={t.seasonsIntensity}
            min={0}
            max={100}
            unit="%"
            value={active.intensity}
            onChange={(intensity) => updateActive({ intensity })}
          />
        </SubRow>

        <SubRow label={t.seasonsSnowOnWindows} hint={t.seasonsSnowOnWindowsHint} open={settings.fxEnabled && active.particleMode !== "none"}>
          <Toggle
            label={t.seasonsSnowOnWindows}
            checked={active.snowOnWindows}
            onChange={(snowOnWindows) => updateActive({ snowOnWindows }, false, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsSettleGround} hint={t.seasonsSettleGroundHint} open={settings.fxEnabled && active.particleMode !== "none"}>
          <Toggle
            label={t.seasonsSettleGround}
            checked={active.settleGround}
            onChange={(settleGround) => updateActive({ settleGround }, false, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsMeltSnow} hint={t.seasonsMeltSnowHint} open={particles === "snow"}>
          <Toggle
            label={t.seasonsMeltSnow}
            checked={active.meltSnow}
            onChange={(meltSnow) => updateActive({ meltSnow }, false, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsAdaptiveFps} hint={t.seasonsAdaptiveFpsHint} open={settings.fxEnabled}>
          <Toggle
            label={t.seasonsAdaptiveFps}
            checked={active.adaptiveFps}
            onChange={(adaptiveFps) => updateActive({ adaptiveFps }, false, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsShowInScreenshots} hint={t.seasonsShowInScreenshotsHint} open={settings.fxEnabled}>
          <Toggle
            label={t.seasonsShowInScreenshots}
            checked={settings.showInScreenshots}
            onChange={(showInScreenshots) =>
              updateSettings((cur) => ({ ...cur, showInScreenshots }), false, true)
            }
          />
        </SubRow>

        <SubRow label={t.seasonsPrimaryMonitorOnly} hint={t.seasonsPrimaryMonitorOnlyHint} open={settings.fxEnabled}>
          <Toggle
            label={t.seasonsPrimaryMonitorOnly}
            checked={settings.primaryMonitorOnly}
            onChange={(primaryMonitorOnly) =>
              updateSettings((cur) => ({ ...cur, primaryMonitorOnly }), false, true)
            }
          />
        </SubRow>
      </Card>

      <Card title={t.seasonsGroupAtmosphere}>
        <CharacterPicker language={t === textsFor("uk") ? "uk" : "en"} config={tuning} active={actor} enabled={settings.fxEnabled}
          onChange={patch => updateSettings(cur => ({
            ...cur,
            fxEnabled: cur.fxEnabled || Boolean(patch.characterMode && patch.characterMode !== "off"),
            mascotConfig: { ...defaultMascotConfig, ...cur.mascotConfig, ...patch },
          }), false, true)} />

        <SubRow label={t.mascotScale} open={hasMascot}>
          <Slider label={t.mascotScale} min={65} max={150} unit="%" value={tuning.scale}
            onChange={(scale) => updateMascot({ scale }, false)} />
        </SubRow>
        <SubRow label={t.mascotTempo} open={hasMascot}>
          <Slider label={t.mascotTempo} min={50} max={160} unit="%" value={tuning.speed}
            onChange={(speed) => updateMascot({ speed }, false)} />
        </SubRow>
        <SubRow label={t.mascotAura} open={hasMascot}>
          <Toggle label={t.mascotAura} checked={tuning.magicAura} onChange={(magicAura) => updateMascot({ magicAura })} />
        </SubRow>
        <SubRow label={t.mascotPalette} open={hasMascot && tuning.magicAura}>
          <div className="aura-picker" data-palette={tuning.auraStyle}>
            <Select<AuraStyle> label={t.mascotPalette} options={auraOptions} value={tuning.auraStyle}
              onChange={(auraStyle) => updateMascot({ auraStyle })} />
          </div>
        </SubRow>
        {([
          ["speechBubbles", t.mascotSpeech],
          ["snowballRoll", t.mascotRoll],
          ["sleighFlights", t.mascotFlights],
        ] as const).map(([key, label]) => (
          <SubRow key={key} label={label} open={actor === "santa"}>
            <Toggle label={label} checked={tuning[key]} onChange={(value) => updateMascot({ [key]: value })} />
          </SubRow>
        ))}

        <SubRow
          label={t.seasonsInteractiveSnowballs}
          hint={t.seasonsInteractiveSnowballsHint}
          open={actor === "santa"}
        >
          <Toggle
            label={t.seasonsInteractiveSnowballs}
            checked={active.interactiveSnowballs}
            onChange={(interactiveSnowballs) => updateActive({ interactiveSnowballs }, false, true)}
          />
        </SubRow>

        <Row label={t.seasonsGarland} hint={t.seasonsGarlandHint}>
          <Toggle
            label={t.seasonsGarland}
            checked={active.garland}
            onChange={(garland) =>
              updateSettings(
                (cur) => ({
                  ...cur,
                  fxEnabled: cur.fxEnabled || garland,
                  active: { ...cur.active, garland },
                }),
                false,
                true,
              )
            }
          />
        </Row>

        <Row label={t.seasonsAurora} hint={t.seasonsAuroraHint}>
          <Toggle
            label={t.seasonsAurora}
            checked={active.aurora}
            onChange={(aurora) =>
              updateSettings(
                (cur) => ({
                  ...cur,
                  fxEnabled: cur.fxEnabled || aurora,
                  active: { ...cur.active, aurora },
                }),
                false,
                true,
              )
            }
          />
        </Row>

        {seasonThemeFor(settings) === "winter" && <Row label={t.seasonsCountdown} hint={t.seasonsCountdownHint}>
          <Toggle
            label={t.seasonsCountdown}
            checked={active.countdown}
            onChange={(countdown) =>
              updateSettings(
                (cur) => ({
                  ...cur,
                  fxEnabled: cur.fxEnabled || countdown,
                  active: { ...cur.active, countdown },
                }),
                false,
                true,
              )
            }
          />
        </Row>}
      </Card>

      <Card title={t.seasonsGroupHarmony}>
        <Row label={t.seasonsDockMaterial} hint={t.seasonsDockMaterialHint}>
          <Select<Appearance>
            label={t.seasonsDockMaterial}
            value={active.dockAppearance}
            options={materialOptions}
            onChange={(dockAppearance) => updateActive({ dockAppearance }, true, true)}
          />
        </Row>

        <Row label={t.seasonsApplyIconTint} hint={t.seasonsApplyIconTintHint}>
          <Toggle
            label={t.seasonsApplyIconTint}
            checked={active.applyIconTint}
            onChange={(applyIconTint) =>
              updateActive(
                {
                  applyIconTint,
                  iconTint: applyIconTint && !active.iconTint ? "#7DD3FC" : active.iconTint,
                },
                true,
                true,
              )
            }
          />
        </Row>

        <SubRow label={t.seasonsIconTintColor} open={active.applyIconTint}>
          <div className="season-tint-row">
            {TINT_PRESETS.map((hex) => (
              <button
                key={hex}
                type="button"
                aria-label={hex}
                className={
                  active.iconTint.toLowerCase() === hex.toLowerCase()
                    ? "season-swatch season-swatch-active"
                    : "season-swatch"
                }
                style={{ background: hex }}
                onClick={() => updateActive({ iconTint: hex }, true, true)}
              />
            ))}
            <input
              type="color"
              className="season-color-input"
              aria-label={t.seasonsIconTintColor}
              value={/^#[0-9a-fA-F]{6}$/.test(active.iconTint) ? active.iconTint : "#7DD3FC"}
              onChange={(event) => updateActive({ iconTint: event.target.value.toUpperCase() }, true)}
            />
          </div>
        </SubRow>

        <Row
          label={t.seasonsWinterCursors}
          hint={cursorsAvailable ? t.seasonsWinterCursorsHint : t.seasonsWinterCursorsMissing}
        >
          <Toggle
            label={t.seasonsWinterCursors}
            checked={active.winterCursors}
            disabled={!cursorsAvailable && !active.winterCursors}
            onChange={(winterCursors) => updateActive({ winterCursors }, false, true)}
          />
        </Row>
      </Card>

      <Card title={t.seasonsGroupAutopilot}>
        <Row label={t.seasonsAutopilotEnabled} hint={t.seasonsAutopilotEnabledHint}>
          <Toggle
            label={t.seasonsAutopilotEnabled}
            checked={autopilot.enabled}
            onChange={(enabled) => updateAutopilot({ enabled }, true)}
          />
        </Row>

        <SubRow label={t.seasonsAutopilotFullscreen} open={autopilot.enabled}>
          <Toggle
            label={t.seasonsAutopilotFullscreen}
            checked={autopilot.pauseOnD3dFullscreen}
            onChange={(pauseOnD3dFullscreen) => updateAutopilot({ pauseOnD3dFullscreen }, true)}
          />
        </SubRow>

        <SubRow label={t.seasonsAutopilotGames} open={autopilot.enabled}>
          <Toggle
            label={t.seasonsAutopilotGames}
            checked={autopilot.pauseInGames}
            onChange={(pauseInGames) => updateAutopilot({ pauseInGames }, true)}
          />
        </SubRow>

        <SubRow
          label={t.seasonsAutopilotGamesList}
          hint={t.seasonsAutopilotGamesHint}
          open={autopilot.enabled && autopilot.pauseInGames}
          stacked
        >
          <textarea
            className="text-input season-textarea"
            rows={2}
            dir="ltr"
            spellCheck={false}
            aria-label={t.seasonsAutopilotGamesList}
            value={gamesText}
            onChange={(event) => {
              const val = event.target.value;
              setGamesText(val);
              updateAutopilot({ games: parseProcessList(val) });
            }}
          />
        </SubRow>

        <SubRow label={t.seasonsAutopilot3d} open={autopilot.enabled}>
          <Toggle
            label={t.seasonsAutopilot3d}
            checked={autopilot.pauseIn3dApps}
            onChange={(pauseIn3dApps) => updateAutopilot({ pauseIn3dApps }, true)}
          />
        </SubRow>

        <SubRow
          label={t.seasonsAutopilot3dList}
          hint={t.seasonsAutopilot3dHint}
          open={autopilot.enabled && autopilot.pauseIn3dApps}
          stacked
        >
          <textarea
            className="text-input season-textarea"
            rows={2}
            dir="ltr"
            spellCheck={false}
            aria-label={t.seasonsAutopilot3dList}
            value={renderText}
            onChange={(event) => {
              const val = event.target.value;
              setRenderText(val);
              updateAutopilot({ renderApps: parseProcessList(val) });
            }}
          />
        </SubRow>
      </Card>

      <Card title={t.seasonsGroupCustomJson}>
        <Row label={t.seasonsSaveNameLabel}>
          <div className="season-inline-actions">
            <input
              type="text"
              className="text-input season-name-input"
              aria-label={t.seasonsSaveNameLabel}
              placeholder={t.seasonsSaveNamePlaceholder}
              value={presetName}
              onChange={(event) => setPresetName(event.target.value)}
            />
            <button
              type="button"
              className="push push-primary"
              disabled={!presetName.trim()}
              onClick={handleSaveCustom}
            >
              {t.seasonsSavePresetAction}
            </button>
          </div>
        </Row>

        <Row label={t.seasonsExportJson} hint={notice || undefined}>
          <div className="season-inline-actions">
            <button type="button" className="push" onClick={handleExportJson}>
              {t.seasonsExportJson}
            </button>
            <button
              type="button"
              className="push"
              onClick={() => {
                setImportOpen(!importOpen);
                setImportError(false);
              }}
            >
              {importOpen ? t.seasonsImportCancel : t.seasonsImportJson}
            </button>
          </div>
        </Row>

        <SubRow
          label={t.seasonsImportJson}
          hint={importError ? t.seasonsImportError : undefined}
          open={importOpen}
          stacked
        >
          <div className="import-settings">
            <textarea
              className="text-input season-textarea"
              rows={5}
              dir="ltr"
              spellCheck={false}
              aria-label={t.seasonsImportPlaceholder}
              placeholder={t.seasonsImportPlaceholder}
              value={importText}
              onChange={(event) => setImportText(event.target.value)}
            />
            <button
              type="button"
              className="push push-primary"
              disabled={!importText.trim()}
              onClick={handleImportJson}
            >
              {t.seasonsImportApply}
            </button>
          </div>
        </SubRow>
      </Card>

      {error ? (
        <div className="error" role="alert">
          <p>{error}</p>
        </div>
      ) : null}
    </>
  );
}
