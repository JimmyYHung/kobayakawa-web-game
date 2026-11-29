-- Add controller (human / ai) to players so AI opponents persist across
-- restarts and can be toggled via set_player_controller.
ALTER TABLE players ADD COLUMN controller TEXT NOT NULL DEFAULT 'human';

-- Backfill any existing rows (should already be 'human' via DEFAULT).
UPDATE players SET controller = 'human' WHERE controller IS NULL;

CREATE INDEX idx_players_controller ON players(controller);
