import React from "react";
import type { LifeEvent } from "../types/game";
import { t } from "../i18n";

interface ChroniclePanelProps {
  events: LifeEvent[];
}

export const ChroniclePanel: React.FC<ChroniclePanelProps> = ({ events }) => {
  const ordered = [...events].reverse();

  return (
    <aside className="panel chronicle-panel" aria-label="Life Chronicle">
      <div className="section-header">
        <h2 className="section-title">{t("chronicle")}</h2>
        <span className="section-count tabular">{t("entries", { count: events.length })}</span>
      </div>

      {ordered.length === 0 ? (
        <p className="empty-note">{t("chronicleEmpty")}</p>
      ) : (
        <div className="chronicle-list">
          {ordered.map((ev, idx) => (
            <article
              key={ev.sequence}
              className={`chronicle-item ${idx === 0 ? "latest" : ""}`}
            >
              <div className="chronicle-item-head">
                <span className="chronicle-title">{ev.title}</span>
                <span className="chronicle-year tabular">
                  {t("year", { year: ev.year })}
                </span>
              </div>
              <p className="chronicle-desc">{ev.description}</p>
            </article>
          ))}
        </div>
      )}
    </aside>
  );
};
