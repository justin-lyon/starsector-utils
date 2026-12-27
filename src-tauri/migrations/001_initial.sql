CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

-- `fit` is JSON: weapons, wings, hullmods, sMods, vents and capacitors.
CREATE TABLE fittings (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    ship_id TEXT NOT NULL,
    fit TEXT NOT NULL,
    saved_at INTEGER NOT NULL
) STRICT;

-- The fitting in progress for each ship.
CREATE TABLE drafts (
    ship_id TEXT PRIMARY KEY,
    fit TEXT NOT NULL
) STRICT;
