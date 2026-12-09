import React from "react";
import type { ActivityView, EventView, GameCalendar, TurnDelta } from "../types/game";
import { HourglassIcon } from "./Icons";

interface ActiveStageProps {
  age: number;
  calendar: GameCalendar;
  actionsRemaining: number;
  pendingEvent: EventView | null;
  activities: ActivityView[];
  lastDelta: TurnDelta | null;
  busy: boolean;
  onAdvanceYear: () => void;
  onChoose: (choiceIndex: number) => void;
  onPerformActivity: (activityId: string) => void;
}

function chanceClass(pct: number): string {
  if (pct >= 70) return "chance-high";
  if (pct >= 45) return "chance-mid";
  return "chance-low";
}

export const ActiveStage: React.FC<ActiveStageProps> = ({
  age,
  calendar,
  actionsRemaining,
  pendingEvent,
  activities,
  lastDelta,
  busy,
  onAdvanceYear,
  onChoose,
  onPerformActivity,
}) => {
  return (
    <section className="panel stage-panel" aria-label="Active Stage">
      <div className="stage-header">
        <span className="stage-year tabular">
          Year {calendar.year} · Age {age}
        </span>
        <span className="stage-calendar tabular">
          {pendingEvent
            ? `Month ${calendar.month}, Day ${calendar.day}`
            : `${actionsRemaining} / 2 Annual Actions Left`}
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
                  <span className="choice-badges">
                    {ch.check_stat && ch.success_chance !== null && (
                      <span
                        className={`choice-cost tabular ${chanceClass(ch.success_chance)}`}
                      >
                        {ch.check_stat} {ch.success_chance}%
                      </span>
                    )}
                    {cost > 0 && (
                      <span
                        className={`choice-cost tabular ${ch.affordable ? "" : "unaffordable"}`}
                      >
                        {ch.affordable ? `-${cost} Gold` : `Need ${cost} Gold`}
                      </span>
                    )}
                  </span>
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
                ? "Spend up to two annual actions to train or prepare, then step forward into your first year."
                : "Spend your annual actions below to hone skills, earn coin, or buy gear before advancing."}
            </p>
          </div>

          {lastDelta && (
            <div className="delta-strip" aria-label="Last Turn Changes">
              {lastDelta.check_succeeded === true && (
                <span className="delta-chip pos">Check Succeeded</span>
              )}
              {lastDelta.check_succeeded === false && (
                <span className="delta-chip neg">Check Failed</span>
              )}
              {lastDelta.annual_wage > 0 && (
                <span className="delta-chip gold tabular">
                  +{lastDelta.annual_wage} Wage
                </span>
              )}
              {lastDelta.health_delta !== 0 && (
                <span
                  className={`delta-chip tabular ${lastDelta.health_delta > 0 ? "pos" : "neg"}`}
                >
                  {lastDelta.health_delta > 0 ? "+" : ""}
                  {lastDelta.health_delta} HP
                </span>
              )}
              {lastDelta.mood_delta !== 0 && (
                <span
                  className={`delta-chip tabular ${lastDelta.mood_delta > 0 ? "pos" : "neg"}`}
                >
                  {lastDelta.mood_delta > 0 ? "+" : ""}
                  {lastDelta.mood_delta} Mood
                </span>
              )}
              {lastDelta.gold_delta !== 0 && lastDelta.annual_wage === 0 && (
                <span
                  className={`delta-chip tabular ${lastDelta.gold_delta > 0 ? "gold" : "neg"}`}
                >
                  {lastDelta.gold_delta > 0 ? "+" : ""}
                  {lastDelta.gold_delta} Gold
                </span>
              )}
              {lastDelta.fame_delta !== 0 && (
                <span
                  className={`delta-chip tabular ${lastDelta.fame_delta > 0 ? "gold" : "neg"}`}
                >
                  {lastDelta.fame_delta > 0 ? "+" : ""}
                  {lastDelta.fame_delta} Fame
                </span>
              )}
              {lastDelta.new_profession && (
                <span className="delta-chip gold">
                  Profession: {lastDelta.new_profession}
                </span>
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

          <div className="activities-section">
            <div className="section-header">
              <h2 className="dossier-section-label" style={{ margin: 0 }}>
                Annual Activities
              </h2>
              <span className="section-count tabular">
                {actionsRemaining} remaining
              </span>
            </div>
            <div className="activities-grid">
              {activities.map((act) => (
                <button
                  key={act.id}
                  type="button"
                  className="activity-card"
                  disabled={busy || !act.available}
                  onClick={() => onPerformActivity(act.id)}
                >
                  <div className="activity-top">
                    <span className="activity-title">{act.label}</span>
                    {act.gold_cost > 0 && (
                      <span className="activity-cost tabular">-{act.gold_cost}g</span>
                    )}
                  </div>
                  <span className="activity-desc">{act.description}</span>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      <div className="stage-footer">
        <span className="shortcut-hint">
          {pendingEvent
            ? "Press 1-4 to choose an option"
            : "Press Enter or Space to age one year"}
        </span>
        <span className="shortcut-hint">Autosaved after every turn</span>
      </div>
    </section>
  );
};
