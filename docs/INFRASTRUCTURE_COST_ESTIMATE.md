# Infrastructure Cost Estimate

> **Everything in this document is an ESTIMATE.** Supabase pricing and FX rates change over time.
> Figures were sourced from public pricing pages and exchange-rate references in December 2026 and
> must be re-checked before any money is committed. No recurring cost is introduced now.

---

## 1. Hard constraints

| Constraint | Value |
|---|---|
| Initial player target | ~100 players |
| Operational infrastructure budget **ceiling** | **IDR 100,000 / month** |
| Development-phase target | **IDR 0 / month** |
| Paid VPS | Not allowed |
| Mandatory cloud DB | Not allowed |
| Paid services without justification | Not allowed |
| Recurring costs without documentation | Not allowed |

The **current state satisfies all of these**: development happens entirely on the developer's
machine with local tooling, and the MVP ships with zero infrastructure.

---

## 2. Cost table — development phase (now)

| Item | Provider | Monthly cost (IDR) | Monthly cost (USD est.) | Status |
|---|---|---|---|---|
| Game engine (Rust) | local | IDR 0 | $0 | Runs on-device, free |
| Local database (SQLite) | local | IDR 0 | $0 | Bundled into the app, free |
| Build/test toolchain (rustc/cargo) | local | IDR 0 | $0 | Free and open source |
| Source control | GitHub (private repo) | IDR 0 | $0 | Free for private repos |
| CI (optional, later) | GitHub Actions | IDR 0 | $0 | Free tier; not yet used |
| Game server / VPS / cloud DB | — | IDR 0 | $0 | **Not used — there is no server** |
| **Total (development)** | | **IDR 0 / month** | **$0 / month** | **Target met** |

No infrastructure is provisioned and no payment method is attached to anything. Development cost is
exclusively the developer's own time and machine.

---

## 3. Cost table — future cloud option (Supabase, ESTIMATE)

This is the *only* scenario in which money could be spent, and it is **deferred** until after MVP
development/testing. Supabase is the **preferred candidate**, not a commitment, and the provider
remains replaceable.

**FX assumption:** `1 USD ≈ IDR 18,400` (mid-market reference, December 2026; ECB reference
≈ IDR 18,398, Indonesian bank e-rate ≈ IDR 18,372–18,392). This is an estimate — use the rate on
the day any payment is actually considered.

### Supabase plan tiers relevant to ~100 players (ESTIMATES)

| Tier | USD / month (est.) | IDR / month (est.) | Key included capacity | Relevant caveat |
|---|---|---|---|---|
| **Free** | $0 | **IDR 0** | 500 MB database, 50k MAU, 1 GB file storage, 5 GB egress, 2 active projects | **Projects are paused after ~1 week of inactivity.** No SLA, no automatic backups. |
| **Pro** | $25 | **≈ IDR 460,000** | 8 GB disk, 100k MAU, 250 GB egress, 100 GB storage, $10 compute credit (covers one Micro instance), daily backups (7 days), no pausing | **Exceeds the IDR 100,000 ceiling by ~4.6×.** |
| Team / Enterprise | $599+ / custom | ≫ IDR 11,000,000 | Multi-project, SSO, SOC2, SLAs | Irrelevant at 100 players; far over budget. |

### Capacity check at 100 players (Free tier, ESTIMATE)

A save for this game is a small text/structured blob (a `GameState` with a character, world
metadata, calendar, RNG state, and an event log — on the order of tens of KB, likely < 100 KB each
even with a long event log). Even with several save slots per player and revisions:

- **Database size:** 100 players × a handful of saves × tens of KB ≈ well under the 500 MB Free-tier
  limit (rough estimate: < 50 MB total).
- **MAU:** 100 active players ≪ 50,000 MAU Free-tier limit.
- **Storage:** payloads ≪ 1 GB Free-tier limit.

**Conclusion:** the Free tier is *capacity*-sufficient for 100 players by a wide margin. The binding
constraint is **not** capacity — it is the **"pauses after ~1 week of inactivity"** rule, which is
a real availability risk for a small game whose traffic may be sporadic, and the fact that the next
tier up (Pro, ~IDR 460k) blows the IDR 100k budget.

---

## 4. The IDR 100,000/month ceiling, honestly applied

The hard ceiling creates a real tension that the plan must acknowledge:

| Option | Monthly cost (est.) | Fits the ceiling? | Honest assessment |
|---|---|---|---|
| No cloud (MVP) | IDR 0 | ✅ | The plan today. Cloud save is deferred. |
| Supabase Free tier | IDR 0 | ✅ (cost) / ⚠️ (availability) | Within budget and capacity-sufficient, but pauses after ~1 week of inactivity and has no SLA — acceptable for a hobby-scale opt-in sync, risky for anything players *depend* on. |
| Supabase Pro tier | ≈ IDR 460,000 | ❌ (~4.6× over) | The only Supabase tier that removes the pausing risk; it is **not affordable** under the ceiling. |
| Self-hosted / other BaaS | varies | unknown | Any paid option must be re-evaluated against the ceiling at decision time. |

**Implication (documented now, acted on later):** under a strict IDR 100,000/month ceiling, a
*guaranteed-uptime* paid cloud backend is out of reach. This is exactly why (a) cloud save is
deferred, (b) the MVP has no server, and (c) `CloudSaveProvider` is a replaceable trait — if the
ceiling holds, the realistic cloud options are a Free-tier Supabase (accepting the pausing caveat)
or a cheap self-hosted/alternative, and the decision must be made with the ceiling as a hard gate,
not silently exceeded.

---

## 5. No recurring cost is introduced now

- Nothing is provisioned; there is no invoice, no subscription, no free-tier account that auto-upgrades.
- The only future spend trigger is the **explicit decision** to ship cloud save, which is gated on
  the `CLOUD_SAVE_ROADMAP.md` milestones and must be re-costed against the table above at that time.
- If a provider is ever selected, this document is the place to record the justification and the
  recurring cost before any card is attached.
