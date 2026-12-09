# Database Migrations

Schema changes are managed by an append-only migration runner in
`crates/game-storage/src/migrations.rs`. Migration SQL is embedded into the
binary at compile time and applied in version order.

## 1. How the runner works

The runner maintains a `schema_migrations` table that records every applied
version. On `open_database`, migrations run automatically before any query.

```sql
CREATE TABLE IF NOT EXISTS schema_migrations (
    version    TEXT PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

The migration list is a compile-time constant:

```rust
const MIGRATIONS: &[(&str, &str)] = &[(
    "0001_initial",
    include_str!("../migrations/0001_initial.sql"),
)];
```

`run(conn)` then:

1. Creates `schema_migrations` if it does not exist.
2. Reads the set of already-applied versions into a `HashSet<String>`.
3. Iterates `MIGRATIONS` in order. For each version **not** in the applied set:
   - opens an `unchecked_transaction` (safe: single connection, single thread,
     no nested transactions possible),
   - executes the migration SQL with `execute_batch`,
   - inserts the version row into `schema_migrations`,
   - commits.

Re-running is a **no-op**: applied versions are skipped, and an in-memory unit
test (`migrations_are_idempotent`) asserts that running twice leaves exactly
`MIGRATIONS.len()` rows.

## 2. Append-only rule

An applied migration must **never be edited**. `0001_initial.sql` opens with a
comment stating this, and it is a hard rule:

> Never edit this file after it ships; add a new migration instead.

Once a migration has shipped and been applied on a real database, its effect is
permanent. Editing it would change the schema only for fresh databases while
existing databases keep the old definition — silently divergent schemas. Any
schema change is a **new** migration with a new version.

## 3. Per-migration transaction

Each migration runs inside its own transaction. If a migration fails mid-way,
its transaction rolls back, so a bad migration cannot leave a half-applied
schema. The version row is written **in the same transaction** as the schema
change, so a committed migration is always both fully applied and recorded —
never one without the other.

## 4. Embedded SQL via `include_str!`

Migration files live in `crates/game-storage/migrations/` and are embedded with
`include_str!`. There is no runtime file lookup: the SQL is baked into the
binary, so the migration set can never drift from the deployed code, and no
filesystem access (or path resolution) is needed at run time — important for the
future Android target where arbitrary file paths are not available.

## 5. How to add a migration

1. Create `crates/game-storage/migrations/NNNN_description.sql` (e.g.
   `0002_regions.sql`). Use a zero-padded, monotonically increasing version
   name; `0002_…`, `0003_…`, and so on.
2. Add an entry to `MIGRATIONS` in the correct order:

   ```rust
   const MIGRATIONS: &[(&str, &str)] = &[
       ("0001_initial", include_str!("../migrations/0001_initial.sql")),
       ("0002_regions", include_str!("../migrations/0002_regions.sql")),
   ];
   ```

3. If the change requires converting existing save data, that logic belongs in
   the migration (or in a save-version upgrade path keyed on `saves.save_version`
   / `SAVE_VERSION`), not in a re-run of `0001_initial`.

Constraints to respect in new migrations:

- Only `CREATE`/`ALTER`/`DROP`/`INSERT` schema DML that is safe to run inside
  the runner's transaction. SQLite does not allow `ALTER` inside a transaction
  in older versions, but the bundled SQLite is recent; test the migration on a
  copy of a real database before shipping.
- Keep FKs `ON DELETE CASCADE` consistent with the existing tables, and add the
  corresponding index when a new table references a save or character.
- Add a unit test (in `migrations.rs` or a new test module) that asserts the
  new table exists after `run`, mirroring `migration_creates_expected_tables`.
