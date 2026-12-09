import { invoke } from "@tauri-apps/api/core";
import type {
  Appearance,
  SaveSlotSummary,
  SessionSnapshot,
  TurnResult,
} from "../types/game";
import { previewStore } from "./browserEngine";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function listSaves(): Promise<SaveSlotSummary[]> {
  if (isTauri()) {
    return invoke<SaveSlotSummary[]>("list_saves");
  }
  return previewStore.listSaves();
}

export async function createLife(
  name: string,
  species: string,
  seed?: number,
  appearance?: Appearance,
): Promise<SessionSnapshot> {
  if (isTauri()) {
    return invoke<SessionSnapshot>("create_life", {
      name,
      species,
      seed: seed ?? null,
      appearance: appearance ?? null,
    });
  }
  return previewStore.createLife(name, species, seed, appearance);
}

export async function loadLife(saveId: string): Promise<SessionSnapshot> {
  if (isTauri()) {
    return invoke<SessionSnapshot>("load_life", { saveId });
  }
  return previewStore.loadLife(saveId);
}

export async function advanceYear(saveId: string): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("advance_year", { saveId });
  }
  return previewStore.advanceYear(saveId);
}

export async function chooseOption(
  saveId: string,
  choiceIndex: number,
): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("choose_option", { saveId, choiceIndex });
  }
  return previewStore.chooseOption(saveId, choiceIndex);
}

export async function performActivity(
  saveId: string,
  activityId: string,
): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("perform_activity_cmd", { saveId, activityId });
  }
  return previewStore.performActivity(saveId, activityId);
}

export async function useItem(
  saveId: string,
  itemId: string,
): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("use_item_cmd", { saveId, itemId });
  }
  return previewStore.useItem(saveId, itemId);
}

export async function deleteLife(saveId: string): Promise<boolean> {
  if (isTauri()) {
    return invoke<boolean>("delete_life", { saveId });
  }
  return previewStore.deleteLife(saveId);
}

export async function backupSaves(): Promise<string> {
  if (isTauri()) {
    return invoke<string>("backup_saves");
  }
  return previewStore.backupSaves();
}
