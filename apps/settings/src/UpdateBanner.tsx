import type { UpdateInfo } from "./config";
import type es from "./i18n/es.json";

type Texts = typeof es;

interface UpdateBannerProps {
  t: Texts;
  info: UpdateInfo;
  onLater: () => void;
  onDownload: () => void;
}

export function UpdateBanner({ t, info, onLater, onDownload }: UpdateBannerProps) {
  return (
    <section className="update" role="status" aria-live="polite">
      <span className="update-icon" aria-hidden="true">↓</span>
      <div className="update-text">
        <p className="update-title">{t.updatesAvailable.replace("{version}", info.version)}</p>
        <p className="update-detail">GitHub · Dragodar02/DriftDock</p>
      </div>
      <div className="update-actions">
        <button type="button" className="push" onClick={onLater}>{t.updateLater}</button>
        <button type="button" className="push push-primary" onClick={onDownload}>{t.updateNow}</button>
      </div>
    </section>
  );
}
