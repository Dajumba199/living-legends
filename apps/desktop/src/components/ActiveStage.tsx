import React from "react";
import type { EventView, GameCalendar, TurnDelta } from "../types/game";
import { professionLabel, t } from "../i18n";
import { HourglassIcon } from "./Icons";

interface ActiveStageProps {
  age: number;
  calendar: GameCalendar;
  pendingEvent: EventView | null;
  lastDelta: TurnDelta | null;
  busy: boolean;
  onAdvanceYear: () => void;
  onChoose: (choiceIndex: number) => void;
}

export const ActiveStage: React.FC<ActiveStageProps> = ({
  age,
  calendar,
  pendingEvent,
  lastDelta,
  busy,
  onAdvanceYear,
  onChoose,
}) => {
  return (
    <section className="panel stage-panel" aria-label="Active Stage">
      <div className="stage-header">
        <span className="stage-year tabular">
          {t("stageYearLine", { year: calendar.year, age })}
        </span>
        <span className="stage-calendar tabular">
          {t("stageCalendar", { month: calendar.month, day: calendar.day })}
        </span>
      </div>

      {pendingEvent ? (
        <div key={pendingEvent.id} className="event-card">
          <div>
            <h1 className="event-title">{pendingEvent.title}</h1>
            <p className="event-prose">{pendingEvent.text}</p>
          </div>

          <div className="choices-list" role="group" aria-label="Event Choices">
            {pendingEvent.choices.map((ch) => {
              const cost = ch.gold_delta < 0 ? Math.abs(ch.gold_delta) : 0;
              return (
                <button
                  key={ch.index}
                  type="button"
                  className="choice-btn"
                  disabled={busy || !ch.affordable}
                  onClick={() => onChoose(ch.index)}
                >
                  <span className="choice-left">
                    <span className="choice-key tabular">{ch.index + 1}</span>
                    <span className="choice-label">{ch.label}</span>
                  </span>
                  {cost > 0 && (
                    <span className={`choice-cost tabular ${ch.affordable ? "" : "unaffordable"}`}>
                      {ch.affordable
                        ? t("cost", { cost })
                        : t("requires", { cost })}
                    </span>
                  )}
                </button>
              );
            })}
          </div>
        </div>
      ) : (
        <div className="quiet-stage">
          <div>
            <h1 className="event-title">
              {age === 0 ? t("storyAwaits") : t("yearPasses", { year: calendar.year })}
            </h1>
            <p className="event-prose">
              {age === 0 ? t("storyAwaitsProse") : t("yearPassesProse")}
            </p>
          </div>

          {lastDelta && (
            <div className="delta-strip" aria-label="Last Turn Changes">
              {lastDelta.health_delta !== 0 && (
                <span className={`delta-chip tabular ${lastDelta.health_delta > 0 ? "pos" : "neg"}`}>
                  {lastDelta.health_delta > 0 ? "+" : ""}
                  {lastDelta.health_delta} HP
                </span>
              )}
              {lastDelta.gold_delta !== 0 && (
                <span className={`delta-chip tabular ${lastDelta.gold_delta > 0 ? "gold" : "neg"}`}>
                  {lastDelta.gold_delta > 0 ? "+" : ""}
                  {lastDelta.gold_delta} Gold
                </span>
              )}
              {lastDelta.new_profession && (
                <span className="delta-chip gold">
                  {t("professionDelta", { name: professionLabel(lastDelta.new_profession) })}
                </span>
              )}
              {lastDelta.new_traits.map((trait) => (
                <span key={trait} className="delta-chip pos">
                  +{trait}
                </span>
              ))}
              {lastDelta.skill_deltas.map((s) => (
                <span key={s.skill} className="delta-chip pos tabular">
                  +{s.delta} {s.skill}
                </span>
              ))}
            </div>
          )}

          <div>
            <button
              type="button"
              className="btn btn-primary btn-lg"
              onClick={onAdvanceYear}
              disabled={busy}
            >
              <HourglassIcon size={17} />
              {busy ? t("advancing") : t("ageOneYear")}
            </button>
          </div>
        </div>
      )}

      <div className="stage-footer">
        <span className="shortcut-hint">
          {pendingEvent ? t("hintChoose") : t("hintAdvance")}
        </span>
        <span className="shortcut-hint">{t("autosaved")}</span>
      </div>
    </section>
  );
};
