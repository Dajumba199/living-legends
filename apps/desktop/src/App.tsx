import React, { useCallback, useEffect, useState } from "react";
import {
  advanceYear,
  backupSaves,
  buyItem,
  chooseOption,
  createLife,
  deleteLife,
  listSaves,
  loadLife,
  shopCatalog,
  succeedLife,
} from "./api/gameApi";
import { ActiveStage } from "./components/ActiveStage";
import { CharacterDossier } from "./components/CharacterDossier";
import { ChroniclePanel } from "./components/ChroniclePanel";
import { ArrowLeftIcon, CheckIcon } from "./components/Icons";
import { MemorialView } from "./components/MemorialView";
import { MarketModal } from "./components/MarketModal";
import { NewLifeModal } from "./components/NewLifeModal";
import { SaveHall } from "./components/SaveHall";
import { getLang, itemName, setLang, t, type Lang } from "./i18n";
import type { SaveSlotSummary, SessionSnapshot, ShopItem, TurnDelta } from "./types/game";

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
  const [lang, setLangState] = useState<Lang>(getLang());
  const [marketItems, setMarketItems] = useState<ShopItem[]>([]);
  const [showMarket, setShowMarket] = useState(false);

  const changeLanguage = useCallback((next: Lang) => {
    setLang(next);
    setLangState(next);
  }, []);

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

  const handleCreateLife = async (name: string, species: string, seed?: number) => {
    setBusy(true);
    try {
      const snap = await createLife(name, species, seed);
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

  const handleDeleteSave = async (saveId: string) => {
    setBusy(true);
    try {
      await deleteLife(saveId);
      await refreshSaves();
      notify(t("chronicleDeleted"));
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
      notify(t("backupWritten", { path }));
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

  const handleSucceed = useCallback(async () => {
    if (!session || busy) return;
    setBusy(true);
    try {
      const snapshot = await succeedLife(session.save_id);
      setSession(snapshot);
      setLastDelta(null);
      await refreshSaves();
    } catch (err) {
      const key = err instanceof Error ? err.message : String(err);
      notify(key === "no heir" ? t("successionFailed") : key, true);
    } finally {
      setBusy(false);
    }
  }, [session, busy, notify, refreshSaves]);

  const openMarket = useCallback(async () => {
    if (!session) return;
    try {
      const catalog = await shopCatalog(session.save_id);
      setMarketItems(catalog);
      setShowMarket(true);
    } catch (err) {
      notify(err instanceof Error ? err.message : String(err), true);
    }
  }, [session, notify]);

  const handleBuy = useCallback(
    async (itemId: string) => {
      if (!session || busy) return;
      setBusy(true);
      try {
        const res = await buyItem(session.save_id, itemId);
        setSession(res.snapshot);
        setLastDelta(res.delta);
        setMarketItems(await shopCatalog(res.snapshot.save_id));
        notify(t("purchaseDone", { name: itemName(itemId) }));
      } catch (err) {
        const key = err instanceof Error ? err.message : String(err);
        const messages: Record<string, string> = {
          not_enough_gold: t("errNotEnoughGold"),
          too_young: t("errTooYoung"),
          already_owned: t("errAlreadyOwned"),
          character_dead: t("errDead"),
          unknown_item: t("errUnknownItem"),
        };
        notify(messages[key] ?? t("errGeneric"), true);
      } finally {
        setBusy(false);
      }
    },
    [session, busy, notify],
  );

  // Global keyboard shortcuts during active play.
  useEffect(() => {
    if (!session || showNewModal) return;
    const onKeyDown = (e: KeyboardEvent) => {
      // Held keys (auto-repeat) must not chain years together: one press, one turn.
      if (e.repeat) return;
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
        // Avoid triggering when a button already has focus (let click handle it).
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
              {t("saveHall")}
            </button>
          )}
          <span className="topbar-brand">Living Legends</span>
        </div>

        <div className="topbar-meta">
          <div className="lang-switch" role="group" aria-label={t("language")}>
            <button
              type="button"
              className={lang === "en" ? "on" : ""}
              aria-pressed={lang === "en"}
              onClick={() => changeLanguage("en")}
            >
              EN
            </button>
            <button
              type="button"
              className={lang === "id" ? "on" : ""}
              aria-pressed={lang === "id"}
              onClick={() => changeLanguage("id")}
            >
              ID
            </button>
          </div>

          {session && (
            <span className="save-badge tabular">
              <CheckIcon size={13} />
              {t("seed", { seed: session.state.world.seed })}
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
          onSucceed={() => void handleSucceed()}
        />
      ) : (
        <main className="game-workspace">
          <CharacterDossier
            character={session.state.character}
            year={session.state.calendar.year}
            onOpenMarket={() => void openMarket()}
          />
          <ActiveStage
            age={session.state.character.age_years}
            calendar={session.state.calendar}
            pendingEvent={session.pending_event}
            lastDelta={lastDelta}
            busy={busy}
            onAdvanceYear={() => void handleAdvanceYear()}
            onChoose={(idx) => void handleChoose(idx)}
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

      {showMarket && session && (
        <MarketModal
          items={marketItems}
          gold={session.state.character.gold}
          age={session.state.character.age_years}
          busy={busy}
          onBuy={(itemId) => void handleBuy(itemId)}
          onClose={() => setShowMarket(false)}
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
