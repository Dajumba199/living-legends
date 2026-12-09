import React from "react";
import type { Character } from "../types/game";
import { CharacterPortrait } from "./CharacterPortrait";
import { CoinIcon, HeartIcon, ShieldIcon, SparkIcon } from "./Icons";

interface CharacterDossierProps {
  character: Character;
  year: number;
  busy: boolean;
  onUseItem: (itemId: string) => void;
}

function lifeStage(age: number): string {
  if (age < 13) return "Childhood";
  if (age < 21) return "Youth";
  if (age < 60) return "Adulthood";
  return "Elder";
}

function legendRank(fame: number): string {
  if (fame >= 140) return "Living Legend";
  if (fame >= 80) return "Hero of the Realm";
  if (fame >= 40) return "Renowned";
  if (fame >= 15) return "Local Name";
  return "Unknown";
}

function vitalityColor(hp: number): string {
  if (hp >= 60) return "var(--vitality-high)";
  if (hp >= 30) return "var(--vitality-mid)";
  return "var(--vitality-low)";
}

function moodColor(mood: number): string {
  if (mood >= 65) return "#6b9ed4";
  if (mood >= 35) return "var(--vitality-mid)";
  return "var(--vitality-low)";
}

export const CharacterDossier: React.FC<CharacterDossierProps> = ({
  character,
  year,
  busy,
  onUseItem,
}) => {
  const skills = Object.entries(character.skills).sort(([a], [b]) => a.localeCompare(b));
  const hpPercent = Math.max(0, Math.min(100, character.health));
  const moodPercent = Math.max(0, Math.min(100, character.mood));

  const attrs = [
    { key: "strength", label: "STR" },
    { key: "intellect", label: "INT" },
    { key: "charisma", label: "CHA" },
    { key: "endurance", label: "END" },
  ];

  return (
    <aside className="panel dossier" aria-label="Character Dossier">
      <div className="dossier-header">
        <CharacterPortrait
          appearance={character.appearance}
          species={character.species}
          ageYears={character.age_years}
          isAlive={character.is_alive}
          size={64}
        />
        <div style={{ minWidth: 0 }}>
          <h2 className="dossier-name">{character.name}</h2>
          <p className="dossier-sub tabular">
            {character.species} · Age {character.age_years} ({lifeStage(character.age_years)})
          </p>
        </div>
      </div>

      <div className="dossier-tags">
        <span className="tag tag-gold tabular">Year {year}</span>
        <span className="tag">{legendRank(character.fame)}</span>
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
          <div
            className="vitality-track"
            role="progressbar"
            aria-valuenow={hpPercent}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div
              className="vitality-fill"
              style={{
                width: `${hpPercent}%`,
                backgroundColor: vitalityColor(character.health),
              }}
            />
          </div>
        </div>

        <div>
          <div className="vitality-row tabular">
            <span className="metric-inline" style={{ color: "var(--text-secondary)" }}>
              <SparkIcon size={14} />
              Mood
            </span>
            <strong>{character.mood} / 100</strong>
          </div>
          <div
            className="vitality-track"
            role="progressbar"
            aria-valuenow={moodPercent}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div
              className="vitality-fill"
              style={{
                width: `${moodPercent}%`,
                backgroundColor: moodColor(character.mood),
              }}
            />
          </div>
        </div>

        <div className="gold-fame-row">
          <div className="gold-row">
            <span className="gold-label">
              <CoinIcon size={15} />
              Gold
            </span>
            <span className="gold-value tabular">{character.gold}</span>
          </div>
          <div className="gold-row">
            <span className="gold-label">
              <SparkIcon size={15} />
              Fame
            </span>
            <span className="gold-value tabular">{character.fame}</span>
          </div>
        </div>
      </div>

      <div>
        <h3 className="dossier-section-label">Attributes</h3>
        <div className="attr-grid tabular">
          {attrs.map((a) => (
            <div key={a.key} className="attr-box">
              <span className="attr-label">{a.label}</span>
              <span className="attr-value">{character.attributes[a.key] ?? 5}</span>
            </div>
          ))}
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

      <div>
        <h3 className="dossier-section-label">Inventory</h3>
        {character.inventory.length === 0 ? (
          <p className="empty-note">Pack is empty.</p>
        ) : (
          <div className="inventory-list">
            {character.inventory.map((item) => (
              <div key={item.item_id} className="inventory-row">
                <span className="inventory-name tabular">
                  {item.name} ×{item.quantity}
                </span>
                {item.item_id === "healing_draught" && (
                  <button
                    type="button"
                    className="btn btn-secondary"
                    style={{ padding: "4px 10px", fontSize: "12px" }}
                    disabled={busy}
                    onClick={() => onUseItem(item.item_id)}
                  >
                    Use
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </aside>
  );
};
