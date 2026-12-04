-- Fail fast instead of queueing behind a lock on a busy table.
SET LOCAL lock_timeout = '1s';
SET LOCAL statement_timeout = '5s';

-- Users sign in with a password or with Google; each way is an identity of one user.
CREATE TABLE users (
    id                uuid PRIMARY KEY DEFAULT uuidv7(),
    email             text NOT NULL UNIQUE,  -- stored lower-cased (domain::users::Email)
    email_verified_at timestamptz,
    created_at        timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE identities (
    provider      text NOT NULL CHECK (provider IN ('password', 'google')),
    subject       text NOT NULL,  -- Google: the account's `sub`; password: the user id
    user_id       uuid NOT NULL REFERENCES users ON DELETE CASCADE,
    password_hash text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (provider, subject),
    CHECK ((provider = 'password') = (password_hash IS NOT NULL))
);
-- New, empty table: a blocking index build is instant.
-- squawk-ignore require-concurrent-index-creation
CREATE INDEX identities_user_id_idx ON identities (user_id);

-- Only a SHA-256 of the session token is stored: a leaked table can't be used to log in.
CREATE TABLE sessions (
    token_hash bytea PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users ON DELETE CASCADE,
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
-- New, empty table: a blocking index build is instant.
-- squawk-ignore require-concurrent-index-creation
CREATE INDEX sessions_user_id_idx ON sessions (user_id);
-- New, empty table: a blocking index build is instant.
-- squawk-ignore require-concurrent-index-creation
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at);
