import React from "react";
import type { LifeEvent } from "../types/game";

interface ChroniclePanelProps {
  events: LifeEvent[];
}

export const ChroniclePanel: React.FC<ChroniclePanelProps> = ({ events }) => {
  const ordered = [...events].reverse();

  return (
    <aside className="panel chronicle-panel" aria-label="Life Chronicle">
      <div className="section-header">
        <h2 className="section-title">Chronicle</h2>
        <span className="section-count tabular">{events.length} entries</span>
      </div>

      {ordered.length === 0 ? (
        <p className="empty-note">
          Your chronicle is blank. Events and choices will be inscribed here as the
          years unfold.
        </p>
      ) : (
        <div className="chronicle-list">
          {ordered.map((ev, idx) => (
            <article
              key={ev.sequence}
              className={`chronicle-item ${idx === 0 ? "latest" : ""}`}
            >
              <div className="chronicle-item-head">
                <span className="chronicle-title">{ev.title}</span>
                <span className="chronicle-year tabular">Year {ev.year}</span>
              </div>
              <p className="chronicle-desc">{ev.description}</p>
            </article>
          ))}
        </div>
      )}
    </aside>
  );
};
