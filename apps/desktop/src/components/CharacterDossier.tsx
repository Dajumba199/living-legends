import React from "react";
import type { Character } from "../types/game";
import { itemName, professionLabel, speciesLabel, t } from "../i18n";
import { CoinIcon, HeartIcon, ShieldIcon, SparkIcon, SpeciesCrest } from "./Icons";

interface CharacterDossierProps {
  character: Character;
  year: number;
  onOpenMarket: () => void;
}

function lifeStage(age: number): string {
  if (age < 13) return t("stageChildhood");
  if (age < 21) return t("stageYouth");
  if (age < 60) return t("stageAdulthood");
  return t("stageElder");
}

function vitalityColor(hp: number): string {
  if (hp >= 60) return "var(--vitality-high)";
  if (hp >= 30) return "var(--vitality-mid)";
  return "var(--vitality-low)";
}

export const CharacterDossier: React.FC<CharacterDossierProps> = ({
  character,
  year,
  onOpenMarket,
}) => {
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
            {t("dossierSub", {
              species: speciesLabel(character.species),
              age: character.age_years,
              stage: lifeStage(character.age_years),
            })}
          </p>
        </div>
      </div>

      <div className="dossier-tags">
        <span className="tag tag-gold tabular">{t("year", { year })}</span>
        {character.profession && (
          <span className="tag">
            <ShieldIcon size={12} />
            {professionLabel(character.profession)}
          </span>
        )}
      </div>

      <div className="stat-block">
        <div>
          <div className="vitality-row tabular">
            <span className="metric-inline" style={{ color: "var(--ink-mid)" }}>
              <HeartIcon size={14} />
              {t("vitality")}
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
            {t("treasury")}
          </span>
          <span className="gold-value tabular">{t("gold", { gold: character.gold })}</span>
        </div>

        <button type="button" className="btn btn-secondary market-open" onClick={onOpenMarket}>
          {t("goToMarket")}
        </button>
      </div>

      {character.inventory.length > 0 && (
        <div>
          <h3 className="dossier-section-label">{t("inventory")}</h3>
          <div className="dossier-tags">
            {character.inventory.map((row) => (
              <span key={row.item_id} className="tag tabular">
                {itemName(row.item_id)}
                {row.quantity > 1 ? ` ×${row.quantity}` : ""}
              </span>
            ))}
          </div>
        </div>
      )}

      {(character.spouse || character.children.length > 0) && (
        <div>
          <h3 className="dossier-section-label">{t("family")}</h3>
          <div className="dossier-tags">
            {character.spouse && (
              <span className="tag">
                {t("spouseLabel")}: {character.spouse}
              </span>
            )}
            {character.children.map((child) => (
              <span key={child.name} className="tag tabular">
                {t("childLine", { name: child.name, age: child.age_years })}
              </span>
            ))}
          </div>
        </div>
      )}

      <div>
        <h3 className="dossier-section-label">{t("traits")}</h3>
        {character.traits.length === 0 ? (
          <p className="empty-note">{t("noTraits")}</p>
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
        <h3 className="dossier-section-label">{t("skills")}</h3>
        {skills.length === 0 ? (
          <p className="empty-note">{t("noSkills")}</p>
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
