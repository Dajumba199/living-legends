import React from "react";
import type { EventView, GameCalendar, TurnDelta } from "../types/game";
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
          Year {calendar.year} · Age {age}
        </span>
        <span className="stage-calendar tabular">
          Month {calendar.month}, Day {calendar.day}
        </span>
      </div>

      {pendingEvent ? (
        <div key={pendingEvent.id} className="event-card">
          <div>
            <p className="event-kicker">Crossroads</p>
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
                      {ch.affordable ? `-${cost} Gold` : `Requires ${cost} Gold`}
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
            <p className="event-kicker">
              {age === 0 ? "A New Beginning" : "The Turning of the Year"}
            </p>
            <h1 className="event-title">
              {age === 0 ? "Your Story Awaits" : `Year ${calendar.year} Passes`}
            </h1>
            <p className="event-prose">
              {age === 0
                ? "Step forward into your first year. Each passing year brings new trials, trades, and turning points."
                : "No fateful crossroads remain unresolved. Advance another year to see what fortune brings."}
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
                <span className="delta-chip gold">Profession: {lastDelta.new_profession}</span>
              )}
              {lastDelta.new_traits.map((t) => (
                <span key={t} className="delta-chip pos">
                  +{t}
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
              {busy ? "Advancing..." : "Age One Year"}
            </button>
          </div>
        </div>
      )}

      <div className="stage-footer">
        <span className="shortcut-hint">
          {pendingEvent
            ? "Press 1-3 to choose an option"
            : "Press Enter or Space to age one year"}
        </span>
        <span className="shortcut-hint">Autosaved after every turn</span>
      </div>
    </section>
  );
};
