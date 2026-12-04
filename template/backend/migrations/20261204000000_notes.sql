-- Fail fast instead of queueing behind a lock on a busy table.
SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

CREATE TABLE notes (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),  -- time-ordered: lists page by id
    title      text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now()
);
