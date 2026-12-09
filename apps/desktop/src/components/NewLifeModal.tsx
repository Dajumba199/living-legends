import React, { useEffect, useState } from "react";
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
      setError("Please enter a character name.");
      return;
    }
    if (!chosenSpecies) {
      setError("Please choose or enter a species.");
      return;
    }
    let parsedSeed: number | undefined;
    if (showSeed && seedText.trim()) {
      const n = Number(seedText.trim());
      if (!Number.isSafeInteger(n) || n < 0) {
        setError("World seed must be a non-negative integer.");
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
          Begin a New Life
        </h2>

        <div className="field-group">
          <label htmlFor="character-name" className="field-label">
            Character Name
          </label>
          <div className="input-row">
            <input
              id="character-name"
              type="text"
              className="text-input"
              placeholder="e.g. Alaric"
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
              Random
            </button>
          </div>
        </div>

        <div className="field-group">
          <div className="section-header">
            <span className="field-label">Species</span>
            <button
              type="button"
              className="btn btn-ghost"
              style={{ padding: "4px 10px", fontSize: "12px" }}
              onClick={() => setCustomMode((v) => !v)}
            >
              {customMode ? "Use Presets" : "Custom Species"}
            </button>
          </div>

          {customMode ? (
            <input
              type="text"
              className="text-input"
              placeholder="e.g. Dragonborn"
              value={customSpecies}
              onChange={(e) => setCustomSpecies(e.target.value)}
              maxLength={32}
            />
          ) : (
            <div className="species-grid" role="radiogroup" aria-label="Species">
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
                    <span>{item}</span>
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
            {showSeed ? "Hide World Seed" : "Specify World Seed (Optional)"}
          </button>
          {showSeed && (
            <input
              type="text"
              inputMode="numeric"
              className="text-input tabular"
              placeholder="Leave blank for random seed"
              value={seedText}
              onChange={(e) => setSeedText(e.target.value)}
            />
          )}
        </div>

        {error && (
          <p style={{ margin: 0, fontSize: "13px", color: "#f3b5b5" }}>{error}</p>
        )}

        <div className="modal-actions">
          <button type="button" className="btn btn-ghost" onClick={onClose} disabled={busy}>
            Cancel
          </button>
          <button type="submit" className="btn btn-primary" disabled={busy}>
            {busy ? "Creating..." : "Start Chronicle"}
          </button>
        </div>
      </form>
    </div>
  );
};
