import React from "react";
import type { GameState } from "../types/game";
import { ArrowLeftIcon, MemorialIcon, PlusIcon } from "./Icons";

interface MemorialViewProps {
  state: GameState;
  onReturnToHall: () => void;
  onNewLife: () => void;
}

export const MemorialView: React.FC<MemorialViewProps> = ({
  state,
  onReturnToHall,
  onNewLife,
}) => {
  const { character, event_log } = state;
  const deathEntry = [...event_log].reverse().find((e) => e.event_type === "death");
  const skills = Object.entries(character.skills).sort((a, b) => b[1] - a[1]);

  return (
    <main className="memorial-wrap">
      <article className="memorial-card">
        <header className="memorial-head">
          <div className="memorial-icon">
            <MemorialIcon size={24} />
          </div>
          <h1 className="memorial-title">{character.name}</h1>
          <p className="memorial-sub">
            {character.species} · Lived {character.age_years} years
            {deathEntry ? ` · ${deathEntry.description}` : ""}
          </p>
        </header>

        <div className="memorial-stats tabular">
          <div className="memorial-stat">
            <div className="memorial-stat-label">Final Wealth</div>
            <div className="memorial-stat-val">{character.gold} Gold</div>
          </div>
          <div className="memorial-stat">
            <div className="memorial-stat-label">Profession</div>
            <div className="memorial-stat-val">{character.profession ?? "None"}</div>
          </div>
          <div className="memorial-stat">
            <div className="memorial-stat-label">Traits Earned</div>
            <div className="memorial-stat-val">{character.traits.length}</div>
          </div>
          <div className="memorial-stat">
            <div className="memorial-stat-label">Chronicle Entries</div>
            <div className="memorial-stat-val">{event_log.length}</div>
          </div>
        </div>

        {(character.traits.length > 0 || skills.length > 0) && (
          <div style={{ display: "grid", gap: "16px" }}>
            {character.traits.length > 0 && (
              <div>
                <h2 className="dossier-section-label">Defining Traits</h2>
                <div className="dossier-tags">
                  {character.traits.map((t) => (
                    <span key={t} className="tag">
                      {t}
                    </span>
                  ))}
                </div>
              </div>
            )}
            {skills.length > 0 && (
              <div>
                <h2 className="dossier-section-label">Mastered Skills</h2>
                <div className="dossier-tags">
                  {skills.map(([k, v]) => (
                    <span key={k} className="tag tabular" style={{ textTransform: "capitalize" }}>
                      {k}: {v}
                    </span>
                  ))}
                </div>
              </div>
            )}
          </div>
        )}

        <div>
          <h2 className="dossier-section-label">Full Life Chronicle</h2>
          <div className="chronicle-list" style={{ maxHeight: "340px" }}>
            {event_log.map((ev) => (
              <div key={ev.sequence} className="chronicle-item">
                <div className="chronicle-item-head">
                  <span className="chronicle-title">{ev.title}</span>
                  <span className="chronicle-year tabular">Year {ev.year}</span>
                </div>
                <p className="chronicle-desc">{ev.description}</p>
              </div>
            ))}
          </div>
        </div>

        <div className="hall-actions" style={{ justifyContent: "space-between" }}>
          <button type="button" className="btn btn-secondary" onClick={onReturnToHall}>
            <ArrowLeftIcon size={16} />
            Return to Save Hall
          </button>
          <button type="button" className="btn btn-primary" onClick={onNewLife}>
            <PlusIcon size={16} />
            Begin a New Life
          </button>
        </div>
      </article>
    </main>
  );
};
