import React, { useState } from "react";
import type { SaveSlotSummary } from "../types/game";
import { CharacterPortrait } from "./CharacterPortrait";
import {
  BackupIcon,
  CoinIcon,
  HeartIcon,
  HourglassIcon,
  PlusIcon,
  QuillIcon,
  SparkIcon,
  TrashIcon,
} from "./Icons";

interface SaveHallProps {
  saves: SaveSlotSummary[];
  busy: boolean;
  onNewLife: () => void;
  onLoadSave: (saveId: string) => void;
  onDeleteSave: (saveId: string) => Promise<void>;
  onBackup: () => void;
}

export const SaveHall: React.FC<SaveHallProps> = ({
  saves,
  busy,
  onNewLife,
  onLoadSave,
  onDeleteSave,
  onBackup,
}) => {
  const [confirmTarget, setConfirmTarget] = useState<SaveSlotSummary | null>(null);

  const handleConfirmDelete = async () => {
    if (!confirmTarget) return;
    const id = confirmTarget.id;
    setConfirmTarget(null);
    await onDeleteSave(id);
  };

  return (
    <main className="save-hall">
      <section className="hall-hero">
        <div>
          <p className="hall-eyebrow">Offline Fantasy Life Simulation</p>
          <h1 className="hall-title">Living Legends</h1>
          <p className="hall-subtitle">
            Craft your character, train attributes, test your fate in 42 crossroads,
            and carve a chronicle that outlives the realm.
          </p>
        </div>

        <div className="hall-actions">
          <button
            type="button"
            className="btn btn-primary btn-lg"
            onClick={onNewLife}
            disabled={busy}
          >
            <PlusIcon size={17} />
            Begin a New Life
          </button>

          {saves.length > 0 && (
            <button
              type="button"
              className="btn btn-secondary btn-lg"
              onClick={onBackup}
              disabled={busy}
            >
              <BackupIcon size={16} />
              Backup Database
            </button>
          )}
        </div>

        <div className="hall-footnote">
          <span>Local SQLite Storage (WAL)</span>
          <span>Deterministic SplitMix64 Engine</span>
        </div>
      </section>

      <section className="hall-slots-panel" aria-label="Saved Chronicles">
        <div className="section-header">
          <h2 className="section-title">Chronicle Slots</h2>
          <span className="section-count tabular">{saves.length} saved</span>
        </div>

        {saves.length === 0 ? (
          <div className="slots-empty">
            <QuillIcon size={28} />
            <h3>No Chronicles Recorded</h3>
            <p>Begin a new life to start your first legend.</p>
          </div>
        ) : (
          <div className="slots-list">
            {saves.map((slot) => (
              <article key={slot.id} className="slot-card">
                <div className="slot-card-top">
                  <div className="slot-identity">
                    <CharacterPortrait
                      appearance={slot.appearance}
                      species={slot.species}
                      ageYears={slot.age_years}
                      isAlive={slot.is_alive}
                      size={48}
                    />
                    <div style={{ minWidth: 0 }}>
                      <h3 className="slot-name">{slot.character_name}</h3>
                      <p className="slot-sub">
                        {slot.species}
                        {slot.profession ? ` · ${slot.profession}` : ""}
                      </p>
                    </div>
                  </div>
                  <span className={`status-pill ${slot.is_alive ? "alive" : "deceased"}`}>
                    {slot.is_alive ? "Living" : "Completed"}
                  </span>
                </div>

                <div className="slot-metrics tabular">
                  <span className="metric-inline">
                    <HourglassIcon size={14} />
                    Age {slot.age_years}
                  </span>
                  <span className="metric-inline">
                    <HeartIcon size={14} />
                    {slot.health} HP
                  </span>
                  <span className="metric-inline">
                    <CoinIcon size={14} />
                    {slot.gold} Gold
                  </span>
                  <span className="metric-inline">
                    <SparkIcon size={14} />
                    {slot.fame} Fame
                  </span>
                </div>

                <div className="slot-footer">
                  <span className="slot-timestamp">Last played {slot.last_played_at}</span>
                  <div className="slot-buttons">
                    <button
                      type="button"
                      className="btn btn-ghost btn-icon"
                      aria-label={`Delete ${slot.character_name}`}
                      onClick={() => setConfirmTarget(slot)}
                      disabled={busy}
                    >
                      <TrashIcon size={15} />
                    </button>
                    <button
                      type="button"
                      className="btn btn-secondary"
                      onClick={() => onLoadSave(slot.id)}
                      disabled={busy}
                    >
                      {slot.is_alive ? "Continue" : "Read Chronicle"}
                    </button>
                  </div>
                </div>
              </article>
            ))}
          </div>
        )}
      </section>

      {confirmTarget && (
        <div
          className="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-labelledby="delete-modal-title"
        >
          <div className="modal-card">
            <h2 id="delete-modal-title" className="modal-title">
              Erase Chronicle?
            </h2>
            <p className="empty-note" style={{ color: "var(--text-secondary)" }}>
              This will permanently delete <strong>{confirmTarget.name}</strong> and its
              entire life history from local storage.
            </p>
            <div className="modal-actions">
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => setConfirmTarget(null)}
              >
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-danger"
                onClick={handleConfirmDelete}
              >
                Delete Permanently
              </button>
            </div>
          </div>
        </div>
      )}
    </main>
  );
};
