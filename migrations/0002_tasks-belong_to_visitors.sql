-- until now every task belonged to nobody.
-- now each one belongs to a visitor
-- we identify this visitor by a random UUID that lives in their
-- browser cookie

DELETE FROM tasks;

-- UUID is a long random identifier.
-- 2f6c1a9e-6f6e-4c3b-9a41-0b8e5d7c1a22
ALTER TABLE tasks ADD COLUMN owner_id UUID NOT NULL;

CREATE INDEX tasks_owner_id_idx ON tasks (owner_id);
