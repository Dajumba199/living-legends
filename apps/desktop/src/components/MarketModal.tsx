import React from "react";
import type { ShopItem } from "../types/game";
import { itemDesc, itemName, t } from "../i18n";

interface MarketModalProps {
  items: ShopItem[];
  gold: number;
  age: number;
  busy: boolean;
  onBuy: (itemId: string) => void;
  onClose: () => void;
}

export const MarketModal: React.FC<MarketModalProps> = ({
  items,
  gold,
  age,
  busy,
  onBuy,
  onClose,
}) => {
  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="market-title"
    >
      <div className="modal-card market-card">
        <div className="market-head">
          <h2 id="market-title" className="modal-title">
            {t("market")}
          </h2>
          <span className="market-purse tabular">{t("marketGold", { gold })}</span>
        </div>

        <p className="market-hint">{t("marketHint")}</p>

        <ul className="market-list">
          {items.map((item) => {
            const blockedByAge = age < item.min_age;
            const sold = !item.repeatable && item.owned;
            const disabled = busy || sold || blockedByAge || !item.affordable;
            return (
              <li key={item.id} className={`market-row ${sold ? "sold" : ""}`}>
                <div className="market-row-main">
                  <span className="market-name">{itemName(item.id)}</span>
                  <span className="market-desc">{itemDesc(item.id)}</span>
                </div>

                <div className="market-row-side">
                  <span className={`market-price tabular ${item.affordable ? "" : "short"}`}>
                    {t("gold", { gold: item.price })}
                  </span>

                  {sold ? (
                    <span className="market-flag">{t("ownedLabel")}</span>
                  ) : blockedByAge ? (
                    <span className="market-flag">{t("needsAge", { age: item.min_age })}</span>
                  ) : (
                    <button
                      type="button"
                      className="btn btn-secondary market-buy"
                      disabled={disabled}
                      onClick={() => onBuy(item.id)}
                    >
                      {t("buy")}
                    </button>
                  )}
                </div>
              </li>
            );
          })}
        </ul>

        <div className="modal-actions">
          <button type="button" className="btn btn-ghost" onClick={onClose}>
            {t("close")}
          </button>
        </div>
      </div>
    </div>
  );
};
