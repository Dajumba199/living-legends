import React, { useState } from "react";
import type { SaveSlotSummary } from "../types/game";
import { professionLabel, speciesLabel, t } from "../i18n";
import {
  BackupIcon,
  CoinIcon,
  HeartIcon,
  HourglassIcon,
  PlusIcon,
  QuillIcon,
  SpeciesCrest,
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
          <h1 className="hall-title">Living Legends</h1>
          <p className="hall-subtitle">{t("hallSubtitle")}</p>
        </div>

        <div className="hall-actions">
          <button
            type="button"
            className="btn btn-primary btn-lg"
            onClick={onNewLife}
            disabled={busy}
          >
            <PlusIcon size={17} />
            {t("newLife")}
          </button>

          {saves.length > 0 && (
            <button
              type="button"
              className="btn btn-secondary btn-lg"
              onClick={onBackup}
              disabled={busy}
            >
              <BackupIcon size={16} />
              {t("backup")}
            </button>
          )}
        </div>

        <div className="hall-footnote">
          <span>{t("footnoteStorage")}</span>
          <span>{t("footnoteEngine")}</span>
        </div>
      </section>

      <section className="hall-slots-panel" aria-label={t("chronicleSlots")}>
        <div className="section-header">
          <h2 className="section-title">{t("chronicleSlots")}</h2>
          <span className="section-count tabular">{t("savedCount", { count: saves.length })}</span>
        </div>

        {saves.length === 0 ? (
          <div className="slots-empty">
            <QuillIcon size={28} />
            <h3>{t("noChronicles")}</h3>
            <p>{t("noChroniclesHint")}</p>
          </div>
        ) : (
          <div className="slots-list">
            {saves.map((slot) => (
              <article key={slot.id} className="slot-card">
                <div className="slot-card-top">
                  <div className="slot-identity">
                    <div className="crest-badge">
                      <SpeciesCrest species={slot.species} size={24} />
                    </div>
                    <div style={{ minWidth: 0 }}>
                      <h3 className="slot-name">{slot.character_name}</h3>
                      <p className="slot-sub">
                        {speciesLabel(slot.species)}
                        {slot.profession ? ` · ${professionLabel(slot.profession)}` : ""}
                      </p>
                    </div>
                  </div>
                  <span className={`status-pill ${slot.is_alive ? "alive" : "deceased"}`}>
                    {slot.is_alive ? t("living") : t("completed")}
                  </span>
                </div>

                <div className="slot-metrics tabular">
                  <span className="metric-inline">
                    <HourglassIcon size={14} />
                    {t("age", { age: slot.age_years })}
                  </span>
                  <span className="metric-inline">
                    <HeartIcon size={14} />
                    {t("hp", { hp: slot.health })}
                  </span>
                  <span className="metric-inline">
                    <CoinIcon size={14} />
                    {t("gold", { gold: slot.gold })}
                  </span>
                </div>

                <div className="slot-footer">
                  <span className="slot-timestamp">
                    {t("lastPlayed", { when: slot.last_played_at })}
                  </span>
                  <div className="slot-buttons">
                    <button
                      type="button"
                      className="btn btn-ghost btn-icon"
                      aria-label={t("deleteSave", { name: slot.character_name })}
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
                      {slot.is_alive ? t("continueLife") : t("readChronicle")}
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
              {t("eraseTitle")}
            </h2>
            <p className="empty-note" style={{ color: "var(--ink-mid)" }}>
              {t("eraseBody", { name: confirmTarget.name })}
            </p>
            <div className="modal-actions">
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => setConfirmTarget(null)}
              >
                {t("cancel")}
              </button>
              <button
                type="button"
                className="btn btn-danger"
                onClick={handleConfirmDelete}
              >
                {t("deleteForever")}
              </button>
            </div>
          </div>
        </div>
      )}
    </main>
  );
};
