-- Prism PostgreSQL Initial Schema (inspired by Umami)

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE IF NOT EXISTS users (
    user_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'admin',
    display_name TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS api_keys (
    api_key_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    key_prefix TEXT NOT NULL,
    key_hash TEXT NOT NULL UNIQUE,
    last_used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS websites (
    website_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    domain TEXT NOT NULL,
    share_id TEXT UNIQUE,
    reset_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_websites_user ON websites(user_id) WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS sessions (
    session_id UUID PRIMARY KEY,
    website_id UUID NOT NULL REFERENCES websites(website_id) ON DELETE CASCADE,
    browser TEXT,
    os TEXT,
    device TEXT,
    screen TEXT,
    language TEXT,
    country CHAR(2),
    region TEXT,
    city TEXT,
    distinct_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sessions_website_created ON sessions(website_id, created_at);
CREATE INDEX IF NOT EXISTS idx_sessions_website_browser ON sessions(website_id, created_at, browser);
CREATE INDEX IF NOT EXISTS idx_sessions_website_os ON sessions(website_id, created_at, os);
CREATE INDEX IF NOT EXISTS idx_sessions_website_device ON sessions(website_id, created_at, device);
CREATE INDEX IF NOT EXISTS idx_sessions_website_country ON sessions(website_id, created_at, country);

CREATE TABLE IF NOT EXISTS website_events (
    event_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    website_id UUID NOT NULL REFERENCES websites(website_id) ON DELETE CASCADE,
    session_id UUID NOT NULL REFERENCES sessions(session_id) ON DELETE CASCADE,
    visit_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    url_path TEXT NOT NULL DEFAULT '/',
    url_query TEXT,
    page_title TEXT,
    hostname TEXT,
    referrer_path TEXT,
    referrer_query TEXT,
    referrer_domain TEXT,
    utm_source TEXT,
    utm_medium TEXT,
    utm_campaign TEXT,
    utm_content TEXT,
    utm_term TEXT,
    event_type INTEGER NOT NULL DEFAULT 1, -- 1 = pageView, 2 = customEvent
    event_name TEXT,
    tag TEXT,
    lcp DOUBLE PRECISION,
    inp DOUBLE PRECISION,
    cls DOUBLE PRECISION,
    fcp DOUBLE PRECISION,
    ttfb DOUBLE PRECISION
);

CREATE INDEX IF NOT EXISTS idx_events_website_created ON website_events(website_id, created_at);
CREATE INDEX IF NOT EXISTS idx_events_website_session_visit ON website_events(website_id, session_id, visit_id);
CREATE INDEX IF NOT EXISTS idx_events_website_url_path ON website_events(website_id, created_at, url_path);
CREATE INDEX IF NOT EXISTS idx_events_website_referrer ON website_events(website_id, created_at, referrer_domain);
CREATE INDEX IF NOT EXISTS idx_events_website_event_name ON website_events(website_id, created_at, event_name);

CREATE TABLE IF NOT EXISTS event_data (
    event_data_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    website_id UUID NOT NULL REFERENCES websites(website_id) ON DELETE CASCADE,
    website_event_id UUID NOT NULL REFERENCES website_events(event_id) ON DELETE CASCADE,
    data_key TEXT NOT NULL,
    string_value TEXT,
    number_value DOUBLE PRECISION,
    data_type INTEGER NOT NULL DEFAULT 1, -- 1=string, 2=number, 3=boolean
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS session_data (
    session_data_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    website_id UUID NOT NULL REFERENCES websites(website_id) ON DELETE CASCADE,
    session_id UUID NOT NULL REFERENCES sessions(session_id) ON DELETE CASCADE,
    data_key TEXT NOT NULL,
    string_value TEXT,
    number_value DOUBLE PRECISION,
    data_type INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (session_id, data_key)
);

CREATE TABLE IF NOT EXISTS shares (
    share_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    website_id UUID NOT NULL REFERENCES websites(website_id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
