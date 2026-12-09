import React, { useCallback, useEffect, useState } from "react";
import {
  advanceYear,
  backupSaves,
  chooseOption,
  createLife,
  deleteLife,
  listSaves,
  loadLife,
  performActivity,
  useItem,
} from "./api/gameApi";
import { ActiveStage } from "./components/ActiveStage";
import { CharacterDossier } from "./components/CharacterDossier";
import { ChroniclePanel } from "./components/ChroniclePanel";
import { ArrowLeftIcon, CheckIcon } from "./components/Icons";
import { MemorialView } from "./components/MemorialView";
import { NewLifeModal } from "./components/NewLifeModal";
import { SaveHall } from "./components/SaveHall";
import type {
  Appearance,
  SaveSlotSummary,
  SessionSnapshot,
  TurnDelta,
} from "./types/game";

interface ToastState {
  message: string;
  isError: boolean;
}

export const App: React.FC = () => {
  const [saves, setSaves] = useState<SaveSlotSummary[]>([]);
  const [session, setSession] = useState<SessionSnapshot | null>(null);
  const [lastDelta, setLastDelta] = useState<TurnDelta | null>(null);
  const [showNewModal, setShowNewModal] = useState(false);
  const [busy, setBusy] = useState(false);
  const [toast, setToast] = useState<ToastState | null>(null);

  const notify = useCallback((message: string, isError = false) => {
    setToast({ message, isError });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const id = window.setTimeout(() => setToast(null), 3600);
    return () => window.clearTimeout(id);
  }, [toast]);

  const refreshSaves = useCallback(async () => {
    try {
      const list = await listSaves();
      setSaves(list);
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    }
  }, [notify]);

  useEffect(() => {
    void refreshSaves();
  }, [refreshSaves]);

  const handleCreateLife = async (
    name: string,
    species: string,
    seed?: number,
    appearance?: Appearance,
  ) => {
    setBusy(true);
    try {
      const snap = await createLife(name, species, seed, appearance);
      setSession(snap);
      setLastDelta(null);
      setShowNewModal(false);
      await refreshSaves();
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  };

  const handleLoadSave = async (saveId: string) => {
    setBusy(true);
    try {
      const snap = await loadLife(saveId);
      setSession(snap);
      setLastDelta(null);
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  };

  const handleAdvanceYear = useCallback(async () => {
    if (!session || busy || !session.state.character.is_alive || session.pending_event) {
      return;
    }
    setBusy(true);
    try {
      const res = await advanceYear(session.save_id);
      setSession(res.snapshot);
      setLastDelta(res.delta);
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  }, [session, busy, notify]);

  const handleChoose = useCallback(
    async (choiceIndex: number) => {
      if (!session || busy || !session.pending_event) return;
      setBusy(true);
      try {
        const res = await chooseOption(session.save_id, choiceIndex);
        setSession(res.snapshot);
        setLastDelta(res.delta);
      } catch (err) {
        notify(err instanceof Error ? err.message : String(err), true);
      } finally {
        setBusy(false);
      }
    },
    [session, busy, notify],
  );

  const handlePerformActivity = useCallback(
    async (activityId: string) => {
      if (!session || busy) return;
      setBusy(true);
      try {
        const res = await performActivity(session.save_id, activityId);
        setSession(res.snapshot);
        setLastDelta(res.delta);
      } catch (err) {
        notify(err instanceof Error ? err.message : String(err), true);
      } finally {
        setBusy(false);
      }
    },
    [session, busy, notify],
  );

  const handleUseItem = useCallback(
    async (itemId: string) => {
      if (!session || busy) return;
      setBusy(true);
      try {
        const res = await useItem(session.save_id, itemId);
        setSession(res.snapshot);
        setLastDelta(res.delta);
        notify("Used Healing Draught (+25 Vitality).");
      } catch (err) {
        notify(err instanceof Error ? err.message : String(err), true);
      } finally {
        setBusy(false);
      }
    },
    [session, busy, notify],
  );

  const handleDeleteSave = async (saveId: string) => {
    setBusy(true);
    try {
      await deleteLife(saveId);
      await refreshSaves();
      notify("Chronicle deleted.");
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  };

  const handleBackup = async () => {
    setBusy(true);
    try {
      const path = await backupSaves();
      notify(`Backup written to ${path}`);
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  };

  const handleReturnToHall = async () => {
    setSession(null);
    setLastDelta(null);
    await refreshSaves();
  };

  // Global keyboard shortcuts during active play.
  useEffect(() => {
    if (!session || showNewModal) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA")) {
        return;
      }
      if (!session.state.character.is_alive) return;

      if (session.pending_event) {
        const idx = Number(e.key) - 1;
        if (
          Number.isInteger(idx) &&
          idx >= 0 &&
          idx < session.pending_event.choices.length
        ) {
          const ch = session.pending_event.choices[idx];
          if (ch.affordable && !busy) {
            e.preventDefault();
            void handleChoose(ch.index);
          }
        }
      } else if ((e.key === "Enter" || e.key === " ") && !busy) {
        if (target && target.tagName === "BUTTON") return;
        e.preventDefault();
        void handleAdvanceYear();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [session, showNewModal, busy, handleAdvanceYear, handleChoose]);

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-left">
          {session && (
            <button
              type="button"
              className="btn btn-ghost"
              style={{ padding: "6px 10px" }}
              onClick={() => void handleReturnToHall()}
            >
              <ArrowLeftIcon size={15} />
              Save Hall
            </button>
          )}
          <span className="topbar-brand">Living Legends</span>
        </div>

        <div className="topbar-meta">
          {session && (
            <span className="save-badge tabular">
              <CheckIcon size={13} />
              Seed {session.state.world.seed}
            </span>
          )}
        </div>
      </header>

      {!session ? (
        <SaveHall
          saves={saves}
          busy={busy}
          onNewLife={() => setShowNewModal(true)}
          onLoadSave={(id) => void handleLoadSave(id)}
          onDeleteSave={handleDeleteSave}
          onBackup={() => void handleBackup()}
        />
      ) : !session.state.character.is_alive ? (
        <MemorialView
          state={session.state}
          onReturnToHall={() => void handleReturnToHall()}
          onNewLife={() => setShowNewModal(true)}
        />
      ) : (
        <main className="game-workspace">
          <CharacterDossier
            character={session.state.character}
            year={session.state.calendar.year}
            busy={busy}
            onUseItem={(itemId) => void handleUseItem(itemId)}
          />
          <ActiveStage
            age={session.state.character.age_years}
            calendar={session.state.calendar}
            actionsRemaining={session.state.actions_remaining}
            pendingEvent={session.pending_event}
            activities={session.available_activities}
            lastDelta={lastDelta}
            busy={busy}
            onAdvanceYear={() => void handleAdvanceYear()}
            onChoose={(idx) => void handleChoose(idx)}
            onPerformActivity={(id) => void handlePerformActivity(id)}
          />
          <ChroniclePanel events={session.state.event_log} />
        </main>
      )}

      {showNewModal && (
        <NewLifeModal
          busy={busy}
          onClose={() => setShowNewModal(false)}
          onCreate={handleCreateLife}
        />
      )}

      {toast && (
        <div className={`toast ${toast.isError ? "error" : ""}`} role="status">
          <span>{toast.message}</span>
        </div>
      )}
    </div>
  );
};
