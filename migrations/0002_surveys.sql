-- Surveys context. Kept compact: integer keys, STRICT types, no
-- redundant indexes, answers stored WITHOUT ROWID.

-- flags: u32 bit set, see SurveyFlags (bit 0 save ip, bit 1 save user agent,
--   bit 2 warn on double submit)
-- access_key: random 63-bit int, shown as base62 in share links
-- color: accent as 0xRRGGBB, NULL = the site's (shown only while the site
--   allows survey colors)
-- revision: current version of the sections and questions. Every save adds
--   one; answers to different revisions are not comparable.
-- updated_at: unix ms of the last content change (create or edit); the survey
--   page's HTTP cache validator
CREATE TABLE surveys (
    id            INTEGER PRIMARY KEY,
    access_key    INTEGER NOT NULL UNIQUE,
    created_by    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name          TEXT    NOT NULL,
    description   TEXT    NOT NULL DEFAULT '',
    flags         INTEGER NOT NULL DEFAULT 0,
    color         INTEGER,
    password_hash TEXT,
    revision      INTEGER NOT NULL DEFAULT 0,
    created_at    INTEGER NOT NULL DEFAULT (unixepoch()),
    updated_at    INTEGER NOT NULL DEFAULT (CAST(unixepoch('subsec') * 1000 AS INTEGER))
) STRICT;
CREATE INDEX surveys_created_by ON surveys(created_by);

-- revision: survey revision these sections and their questions belong to.
--   Older revisions stay while they have responses.
CREATE TABLE sections (
    id          INTEGER PRIMARY KEY,
    survey_id   INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    revision    INTEGER NOT NULL,
    position    INTEGER NOT NULL,
    description TEXT    NOT NULL DEFAULT ''
) STRICT;
CREATE INDEX sections_survey ON sections(survey_id, revision, position);

-- kind: 0 text, 1 rich text, 2 number, 3 choice, 4 switch, 5 file.
--   Codes live in store.rs; never renumber.
-- options: choice labels, one per line.
-- min, max: choice = pick count bounds; number = optional bounds,
--   scaled by 10^decimals. NULL for other kinds.
-- decimals: number fraction digits.
CREATE TABLE questions (
    id          INTEGER PRIMARY KEY,
    section_id  INTEGER NOT NULL REFERENCES sections(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    kind        INTEGER NOT NULL,
    required    INTEGER NOT NULL DEFAULT 0,
    text        TEXT    NOT NULL,
    description TEXT    NOT NULL DEFAULT '',
    options     TEXT    NOT NULL DEFAULT '',
    min         INTEGER,
    max         INTEGER,
    decimals    INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX questions_section ON questions(section_id, position);

-- Conditions for showing a question: it shows only while all of its
-- conditions match, and always if it has none. A hidden question is not
-- required and its answer is not stored.
-- source: survey-wide index (from 0, display order) of an earlier choice,
--   switch or number question in the same revision. An index, not an id:
--   the editor has no ids.
-- value: by the source's kind: choice = bitmask, matches if any of these
--   options is picked; switch = 1 matches on, 0 off; number = lowest
--   matching answer scaled by the source's 10^decimals, NULL = no bound.
-- max: number = highest matching answer, scaled; NULL = no bound.
CREATE TABLE conditions (
    question_id INTEGER NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    source      INTEGER NOT NULL,
    value       INTEGER,
    max         INTEGER,
    PRIMARY KEY (question_id, position)
) STRICT, WITHOUT ROWID;

-- revision: survey revision that was answered.
-- ip (4 or 16 raw bytes) and user_agent only kept when survey flags allow
CREATE TABLE responses (
    id         INTEGER PRIMARY KEY,
    survey_id  INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    revision   INTEGER NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    ip         BLOB,
    user_agent TEXT
) STRICT;
CREATE INDEX responses_survey ON responses(survey_id, revision);

-- value by question kind: TEXT for text and rich text; INTEGER for
-- number (scaled by 10^decimals), choice (bitmask of picked options),
-- switch (0/1) and file (files.id). Unanswered optional questions are
-- not stored; visible switches always are. Hidden questions (see
-- conditions) have no answers.
-- question_id has no FK on purpose: an FK would need its own index (size)
-- or full scans on question delete. Rows go with their response.
CREATE TABLE answers (
    response_id INTEGER NOT NULL REFERENCES responses(id) ON DELETE CASCADE,
    question_id INTEGER NOT NULL,
    value       ANY     NOT NULL,
    PRIMARY KEY (response_id, question_id)
) STRICT, WITHOUT ROWID;

-- Uploaded files. Bytes live in the file store under storage_key;
-- the app deletes them there when it deletes rows here.
CREATE TABLE files (
    id           INTEGER PRIMARY KEY,
    response_id  INTEGER NOT NULL REFERENCES responses(id) ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    content_type TEXT    NOT NULL,
    size         INTEGER NOT NULL,
    storage_key  TEXT    NOT NULL
) STRICT;
CREATE INDEX files_response ON files(response_id);
