import React, { useEffect, useState } from "react";
import type { Appearance } from "../types/game";
import {
  ACCESSORY_LABELS,
  CharacterPortrait,
  EYE_STYLE_LABELS,
  EYE_SWATCHES,
  FACIAL_HAIR_LABELS,
  HAIR_STYLE_LABELS,
  HAIR_SWATCHES,
  SKIN_SWATCHES,
  randomAppearance,
} from "./CharacterPortrait";
import { SpeciesCrest } from "./Icons";

interface NewLifeModalProps {
  busy: boolean;
  onClose: () => void;
  onCreate: (
    name: string,
    species: string,
    seed?: number,
    appearance?: Appearance,
  ) => Promise<void>;
}

const PRESET_SPECIES = [
  { name: "Human", meta: "Balanced · 105y" },
  { name: "Elf", meta: "+INT/CHA · 180y" },
  { name: "Dwarf", meta: "+STR/END · 140y" },
  { name: "Halfling", meta: "+CHA/Lucky · 115y" },
] as const;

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

function cycleIndex(current: number, delta: number, count: number): number {
  return (current + delta + count) % count;
}

export const NewLifeModal: React.FC<NewLifeModalProps> = ({
  busy,
  onClose,
  onCreate,
}) => {
  const [name, setName] = useState("");
  const [species, setSpecies] = useState<string>("Human");
  const [customMode, setCustomMode] = useState(false);
  const [customSpecies, setCustomSpecies] = useState("");
  const [appearance, setAppearance] = useState<Appearance>(() =>
    randomAppearance("Human"),
  );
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

  const activeSpecies = (customMode ? customSpecies : species).trim() || "Human";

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
    await onCreate(trimmedName, chosenSpecies, parsedSeed, appearance);
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="new-life-title"
    >
      <form className="modal-card modal-card-wide" onSubmit={handleSubmit}>
        <div className="section-header">
          <h2 id="new-life-title" className="modal-title">
            Begin a New Life
          </h2>
          <button
            type="button"
            className="btn btn-ghost"
            style={{ padding: "5px 10px", fontSize: "12px" }}
            onClick={() => setAppearance(randomAppearance(activeSpecies))}
          >
            Randomize Look
          </button>
        </div>

        <div className="new-life-grid">
          {/* Left column: Portrait Preview + Name + Species */}
          <div className="new-life-col">
            <div className="portrait-preview-card">
              <CharacterPortrait
                appearance={appearance}
                species={activeSpecies}
                ageYears={20}
                size={128}
              />
              <div style={{ minWidth: 0 }}>
                <div className="portrait-preview-name">
                  {name.trim() || "Unnamed Legend"}
                </div>
                <div className="portrait-preview-sub">{activeSpecies}</div>
              </div>
            </div>

            <div className="field-group">
              <label htmlFor="character-name" className="field-label">
                Character Name
              </label>
              <div className="input-row">
                <input
                  id="character-name"
                  type="text"
                  className="text-input"
                  placeholder="e.g. Seraphina"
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
                  {customMode ? "Use Presets" : "Custom"}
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
                    const selected = species === item.name;
                    return (
                      <button
                        key={item.name}
                        type="button"
                        role="radio"
                        aria-checked={selected}
                        className={`species-card ${selected ? "selected" : ""}`}
                        onClick={() => setSpecies(item.name)}
                      >
                        <SpeciesCrest species={item.name} size={20} />
                        <div>
                          <div style={{ fontWeight: 600, fontSize: "13px" }}>
                            {item.name}
                          </div>
                          <div style={{ fontSize: "11px", color: "var(--text-muted)" }}>
                            {item.meta}
                          </div>
                        </div>
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          </div>

          {/* Right column: Face Customizer + Optional Seed */}
          <div className="new-life-col">
            <div className="field-group">
              <span className="field-label">Skin Tone</span>
              <div className="swatch-row">
                {SKIN_SWATCHES.map((sw, idx) => (
                  <button
                    key={sw.label}
                    type="button"
                    className={`swatch-btn ${appearance.skin_tone === idx ? "active" : ""}`}
                    style={{ backgroundColor: sw.hex }}
                    aria-label={`Skin ${sw.label}`}
                    title={sw.label}
                    onClick={() =>
                      setAppearance((a) => ({ ...a, skin_tone: idx }))
                    }
                  />
                ))}
              </div>
            </div>

            <div className="field-group">
              <span className="field-label">Hair Color</span>
              <div className="swatch-row">
                {HAIR_SWATCHES.map((sw, idx) => (
                  <button
                    key={sw.label}
                    type="button"
                    className={`swatch-btn ${appearance.hair_color === idx ? "active" : ""}`}
                    style={{ backgroundColor: sw.hex }}
                    aria-label={`Hair ${sw.label}`}
                    title={sw.label}
                    onClick={() =>
                      setAppearance((a) => ({ ...a, hair_color: idx }))
                    }
                  />
                ))}
              </div>
            </div>

            <div className="field-group">
              <span className="field-label">Eye Color</span>
              <div className="swatch-row">
                {EYE_SWATCHES.map((sw, idx) => (
                  <button
                    key={sw.label}
                    type="button"
                    className={`swatch-btn ${appearance.eye_color === idx ? "active" : ""}`}
                    style={{ backgroundColor: sw.hex }}
                    aria-label={`Eyes ${sw.label}`}
                    title={sw.label}
                    onClick={() =>
                      setAppearance((a) => ({ ...a, eye_color: idx }))
                    }
                  />
                ))}
              </div>
            </div>

            <div className="cycle-grid">
              <CyclePicker
                label="Hair Style"
                value={HAIR_STYLE_LABELS[appearance.hair_style]}
                onPrev={() =>
                  setAppearance((a) => ({
                    ...a,
                    hair_style: cycleIndex(a.hair_style, -1, HAIR_STYLE_LABELS.length),
                  }))
                }
                onNext={() =>
                  setAppearance((a) => ({
                    ...a,
                    hair_style: cycleIndex(a.hair_style, 1, HAIR_STYLE_LABELS.length),
                  }))
                }
              />
              <CyclePicker
                label="Eye Expression"
                value={EYE_STYLE_LABELS[appearance.eye_style]}
                onPrev={() =>
                  setAppearance((a) => ({
                    ...a,
                    eye_style: cycleIndex(a.eye_style, -1, EYE_STYLE_LABELS.length),
                  }))
                }
                onNext={() =>
                  setAppearance((a) => ({
                    ...a,
                    eye_style: cycleIndex(a.eye_style, 1, EYE_STYLE_LABELS.length),
                  }))
                }
              />
              <CyclePicker
                label="Facial Hair"
                value={FACIAL_HAIR_LABELS[appearance.facial_hair]}
                onPrev={() =>
                  setAppearance((a) => ({
                    ...a,
                    facial_hair: cycleIndex(a.facial_hair, -1, FACIAL_HAIR_LABELS.length),
                  }))
                }
                onNext={() =>
                  setAppearance((a) => ({
                    ...a,
                    facial_hair: cycleIndex(a.facial_hair, 1, FACIAL_HAIR_LABELS.length),
                  }))
                }
              />
              <CyclePicker
                label="Accessory"
                value={ACCESSORY_LABELS[appearance.accessory]}
                onPrev={() =>
                  setAppearance((a) => ({
                    ...a,
                    accessory: cycleIndex(a.accessory, -1, ACCESSORY_LABELS.length),
                  }))
                }
                onNext={() =>
                  setAppearance((a) => ({
                    ...a,
                    accessory: cycleIndex(a.accessory, 1, ACCESSORY_LABELS.length),
                  }))
                }
              />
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
          </div>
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

interface CyclePickerProps {
  label: string;
  value: string;
  onPrev: () => void;
  onNext: () => void;
}

const CyclePicker: React.FC<CyclePickerProps> = ({ label, value, onPrev, onNext }) => (
  <div className="cycle-picker">
    <span className="cycle-label">{label}</span>
    <div className="cycle-controls">
      <button
        type="button"
        className="cycle-arrow"
        aria-label={`Previous ${label}`}
        onClick={onPrev}
      >
        &lsaquo;
      </button>
      <span className="cycle-value">{value}</span>
      <button
        type="button"
        className="cycle-arrow"
        aria-label={`Next ${label}`}
        onClick={onNext}
      >
        &rsaquo;
      </button>
    </div>
  </div>
);
