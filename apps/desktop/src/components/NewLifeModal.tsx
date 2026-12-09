import React, { useEffect, useState } from "react";
import { speciesLabel, t } from "../i18n";
import { SpeciesCrest } from "./Icons";

interface NewLifeModalProps {
  busy: boolean;
  onClose: () => void;
  onCreate: (name: string, species: string, seed?: number) => Promise<void>;
}

const PRESET_SPECIES = ["Human", "Elf", "Dwarf", "Halfling"] as const;
const SAMPLE_NAMES = [
  "Alaric",
  "Lyra",
  "Thorin",
  "Rowan",
  "Seraphina",
  "Kaelen",
  "Bram",
  "Isolde",
];

export const NewLifeModal: React.FC<NewLifeModalProps> = ({
  busy,
  onClose,
  onCreate,
}) => {
  const [name, setName] = useState("");
  const [species, setSpecies] = useState<string>("Human");
  const [customMode, setCustomMode] = useState(false);
  const [customSpecies, setCustomSpecies] = useState("");
  const [showSeed, setShowSeed] = useState(false);
  const [seedText, setSeedText] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  const handleRandomName = () => {
    const next = SAMPLE_NAMES[Math.floor(Math.random() * SAMPLE_NAMES.length)];
    setName(next);
    setError(null);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmedName = name.trim();
    const chosenSpecies = (customMode ? customSpecies : species).trim();
    if (!trimmedName) {
      setError(t("errName"));
      return;
    }
    if (!chosenSpecies) {
      setError(t("errSpecies"));
      return;
    }
    let parsedSeed: number | undefined;
    if (showSeed && seedText.trim()) {
      const n = Number(seedText.trim());
      if (!Number.isSafeInteger(n) || n < 0) {
        setError(t("errSeed"));
        return;
      }
      parsedSeed = n;
    }
    setError(null);
    await onCreate(trimmedName, chosenSpecies, parsedSeed);
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="new-life-title"
    >
      <form className="modal-card" onSubmit={handleSubmit}>
        <h2 id="new-life-title" className="modal-title">
          {t("newLife")}
        </h2>

        <div className="field-group">
          <label htmlFor="character-name" className="field-label">
            {t("nameLabel")}
          </label>
          <div className="input-row">
            <input
              id="character-name"
              type="text"
              className="text-input"
              placeholder={t("namePlaceholder")}
              value={name}
              onChange={(e) => setName(e.target.value)}
              autoFocus
              maxLength={48}
            />
            <button
              type="button"
              className="btn btn-secondary"
              onClick={handleRandomName}
            >
              {t("random")}
            </button>
          </div>
        </div>

        <div className="field-group">
          <div className="section-header">
            <span className="field-label">{t("species")}</span>
            <button
              type="button"
              className="btn btn-ghost"
              style={{ padding: "4px 10px", fontSize: "12px" }}
              onClick={() => setCustomMode((v) => !v)}
            >
              {customMode ? t("usePresets") : t("customSpecies")}
            </button>
          </div>

          {customMode ? (
            <input
              type="text"
              className="text-input"
              placeholder={t("customSpeciesPlaceholder")}
              value={customSpecies}
              onChange={(e) => setCustomSpecies(e.target.value)}
              maxLength={32}
            />
          ) : (
            <div className="species-grid" role="radiogroup" aria-label={t("species")}>
              {PRESET_SPECIES.map((item) => {
                const selected = species === item;
                return (
                  <button
                    key={item}
                    type="button"
                    role="radio"
                    aria-checked={selected}
                    className={`species-card ${selected ? "selected" : ""}`}
                    onClick={() => setSpecies(item)}
                  >
                    <SpeciesCrest species={item} size={22} />
                    <span>{speciesLabel(item)}</span>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        <div className="field-group">
          <button
            type="button"
            className="btn btn-ghost"
            style={{ alignSelf: "flex-start", padding: "4px 10px", fontSize: "12px" }}
            onClick={() => setShowSeed((v) => !v)}
          >
            {showSeed ? t("hideSeed") : t("specifySeed")}
          </button>
          {showSeed && (
            <input
              type="text"
              inputMode="numeric"
              className="text-input tabular"
              placeholder={t("seedPlaceholder")}
              value={seedText}
              onChange={(e) => setSeedText(e.target.value)}
            />
          )}
        </div>

        {error && (
          <p style={{ margin: 0, fontSize: "13px", color: "var(--wax)" }}>{error}</p>
        )}

        <div className="modal-actions">
          <button type="button" className="btn btn-ghost" onClick={onClose} disabled={busy}>
            {t("cancel")}
          </button>
          <button type="submit" className="btn btn-primary" disabled={busy}>
            {busy ? t("creating") : t("startChronicle")}
          </button>
        </div>
      </form>
    </div>
  );
};
