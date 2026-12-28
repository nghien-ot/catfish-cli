-- A thread is a row whose parent_id is set.
CREATE TABLE discord_channels (
    id              BIGINT PRIMARY KEY,
    parent_id       BIGINT,
    name            TEXT NOT NULL,
    -- Every message up to this one is stored. Only backfill moves it.
    last_message_id BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE discord_events (
    seq         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind        TEXT NOT NULL CHECK (kind IN ('message', 'edit', 'delete')),
    channel_id  BIGINT NOT NULL,
    thread_id   BIGINT,
    message_id  BIGINT NOT NULL,
    -- Tells edits of one message apart. 0 for messages and deletes.
    revision    BIGINT NOT NULL DEFAULT 0,
    author_id   BIGINT,
    author_name TEXT,
    is_self     BOOLEAN NOT NULL,
    text        TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL,
    raw         JSONB NOT NULL,
    UNIQUE (message_id, kind, revision)
);

CREATE INDEX discord_events_channel_seq ON discord_events (channel_id, seq);
