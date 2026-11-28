CREATE TABLE archived (
    session_id TEXT PRIMARY KEY NOT NULL
) STRICT;

CREATE TABLE titles (
    session_id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL
) STRICT;
