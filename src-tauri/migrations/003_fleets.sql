CREATE TABLE fleets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL
) STRICT;

-- The saved fittings in each fleet. Deleting a fitting takes it out of every fleet.
CREATE TABLE fleet_fittings (
    fleet_id TEXT NOT NULL REFERENCES fleets (id) ON DELETE CASCADE,
    fitting_id TEXT NOT NULL REFERENCES fittings (id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    PRIMARY KEY (fleet_id, fitting_id)
) STRICT;
