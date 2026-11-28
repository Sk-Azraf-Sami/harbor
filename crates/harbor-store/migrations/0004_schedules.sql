CREATE TABLE schedules (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    cwd TEXT NOT NULL,
    prompt TEXT NOT NULL,
    model TEXT,
    next_unix INTEGER NOT NULL,
    daily INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    last_run_unix INTEGER
) STRICT;
