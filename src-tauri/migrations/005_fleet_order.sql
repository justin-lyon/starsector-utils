-- Where the player put the fleet. Empty until they first move one, and for fleets added since.
ALTER TABLE fleets ADD COLUMN position INTEGER;
