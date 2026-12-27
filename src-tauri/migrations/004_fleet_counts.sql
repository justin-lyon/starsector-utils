-- How many ships in the fleet use the fitting.
ALTER TABLE fleet_fittings ADD COLUMN count INTEGER NOT NULL DEFAULT 1 CHECK (count > 0);
