import React from "react";
import type { Character } from "../types/game";
import { CoinIcon, HeartIcon, ShieldIcon, SparkIcon, SpeciesCrest } from "./Icons";

interface CharacterDossierProps {
  character: Character;
  year: number;
}

function lifeStage(age: number): string {
  if (age < 13) return "Childhood";
  if (age < 21) return "Youth";
  if (age < 60) return "Adulthood";
  return "Elder";
}

function vitalityColor(hp: number): string {
  if (hp >= 60) return "var(--vitality-high)";
  if (hp >= 30) return "var(--vitality-mid)";
  return "var(--vitality-low)";
}

export const CharacterDossier: React.FC<CharacterDossierProps> = ({ character, year }) => {
  const skills = Object.entries(character.skills).sort(([a], [b]) => a.localeCompare(b));
  const hpPercent = Math.max(0, Math.min(100, character.health));

  return (
    <aside className="panel dossier" aria-label="Character Dossier">
      <div className="dossier-header">
        <div className="crest-badge">
          <SpeciesCrest species={character.species} size={24} />
        </div>
        <div>
          <h2 className="dossier-name">{character.name}</h2>
          <p className="dossier-sub tabular">
            {character.species} · Age {character.age_years} ({lifeStage(character.age_years)})
          </p>
        </div>
      </div>

      <div className="dossier-tags">
        <span className="tag tag-gold tabular">Year {year}</span>
        {character.profession && (
          <span className="tag">
            <ShieldIcon size={12} />
            {character.profession}
          </span>
        )}
      </div>

      <div className="stat-block">
        <div>
          <div className="vitality-row tabular">
            <span className="metric-inline" style={{ color: "var(--text-secondary)" }}>
              <HeartIcon size={14} />
              Vitality
            </span>
            <strong>{character.health} / 100</strong>
          </div>
          <div className="vitality-track" role="progressbar" aria-valuenow={hpPercent} aria-valuemin={0} aria-valuemax={100}>
            <div
              className="vitality-fill"
              style={{
                width: `${hpPercent}%`,
                backgroundColor: vitalityColor(character.health),
              }}
            />
          </div>
        </div>

        <div className="gold-row">
          <span className="gold-label">
            <CoinIcon size={15} />
            Treasury
          </span>
          <span className="gold-value tabular">{character.gold} Gold</span>
        </div>
      </div>

      <div>
        <h3 className="dossier-section-label">Traits</h3>
        {character.traits.length === 0 ? (
          <p className="empty-note">No defining traits yet.</p>
        ) : (
          <div className="dossier-tags">
            {character.traits.map((trait) => (
              <span key={trait} className="tag">
                <SparkIcon size={11} />
                {trait}
              </span>
            ))}
          </div>
        )}
      </div>

      <div>
        <h3 className="dossier-section-label">Skills</h3>
        {skills.length === 0 ? (
          <p className="empty-note">No trained skills yet.</p>
        ) : (
          <div className="skill-list">
            {skills.map(([skill, value]) => {
              const pct = Math.max(8, Math.min(100, value * 10));
              return (
                <div key={skill} className="skill-item">
                  <div className="skill-meta">
                    <span>{skill}</span>
                    <span className="tabular">{value}</span>
                  </div>
                  <div className="skill-track">
                    <div className="skill-fill" style={{ width: `${pct}%` }} />
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </aside>
  );
};
