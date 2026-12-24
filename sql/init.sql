-- Simul8:Openbanking schema - the market venue, FIX/OUCH and venue-feed outside world
-- (design reference: design/sentin8-simul8-simulators-design.md 2.3 DATA-6;
-- this file is the SQL truth for it).
--
-- Schema `openbanking`, database `simul8`, role `simul8_openbanking_service`
-- (bypass_rls: false). Every tenant table carries ENABLE + FORCE ROW LEVEL
-- SECURITY with the platform tenant predicate.

CREATE SCHEMA IF NOT EXISTS openbanking;

CREATE TABLE IF NOT EXISTS openbanking.simulators (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id          uuid NOT NULL,
    family          text NOT NULL DEFAULT 'openbanking',
    simulator       text NOT NULL,
    enabled         boolean NOT NULL DEFAULT false,
    active_scenario text,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (env_id, simulator)
);

CREATE TABLE IF NOT EXISTS openbanking.scenarios (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id          uuid NOT NULL,
    family          text NOT NULL DEFAULT 'openbanking',
    simulator       text NOT NULL,
    name            text NOT NULL,
    description     text NOT NULL DEFAULT '',
    script          jsonb NOT NULL DEFAULT '{}',
    active          boolean NOT NULL DEFAULT false,
    activated_at    timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (env_id, simulator, name)
);

CREATE TABLE IF NOT EXISTS openbanking.runs (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id          uuid NOT NULL,
    simulator       text NOT NULL,
    scenario        text,
    request         jsonb NOT NULL DEFAULT '{}',
    response        jsonb NOT NULL DEFAULT '{}',
    outcome         text NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_openbanking_runs_env_created
    ON openbanking.runs (env_id, created_at DESC);

CREATE TABLE IF NOT EXISTS openbanking.seeds (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id          uuid NOT NULL,
    kind            text NOT NULL,
    row             jsonb NOT NULL DEFAULT '{}',
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_openbanking_seeds_env_kind
    ON openbanking.seeds (env_id, kind);

CREATE TABLE IF NOT EXISTS openbanking.outbox (
    id                  uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id              uuid NOT NULL,
    event_type          text NOT NULL,
    stream_family       text NOT NULL,
    payload             jsonb NOT NULL,
    publisher_id_token  text,
    publisher_subject   text,
    relayed             boolean NOT NULL DEFAULT false,
    relayed_at          timestamptz,
    relay_attempts      int NOT NULL DEFAULT 0,
    next_retry_at       timestamptz,
    created_at          timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_openbanking_outbox_unrelayed
    ON openbanking.outbox (created_at) WHERE relayed = false;

CREATE TABLE IF NOT EXISTS openbanking.audit_journal (
    id                   uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    env_id               uuid NOT NULL,
    action               text NOT NULL,
    target_resource_type text,
    target_resource_id   text,
    actor_user_id        text,
    actor_subject_type   text,
    severity             text NOT NULL DEFAULT 'info',
    correlation_id       text,
    before_state         jsonb,
    after_state          jsonb,
    details              jsonb,
    pushed               boolean NOT NULL DEFAULT false,
    pushed_at            timestamptz,
    created_at           timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_openbanking_audit_journal_unpushed
    ON openbanking.audit_journal (created_at) WHERE pushed = false;

DO $$
DECLARE t text;
BEGIN
    FOREACH t IN ARRAY ARRAY['simulators', 'scenarios', 'runs', 'seeds'] LOOP
        EXECUTE format('ALTER TABLE openbanking.%I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('ALTER TABLE openbanking.%I FORCE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS %I_dml ON openbanking.%I', t, t);
        EXECUTE format(
            'CREATE POLICY %I_dml ON openbanking.%I '
            'USING (sentin8_context_initialized() AND env_id = sentin8_current_env_id()) '
            'WITH CHECK (sentin8_context_initialized() AND env_id = sentin8_current_env_id())',
            t, t);
    END LOOP;
END $$;

ALTER TABLE openbanking.outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE openbanking.outbox FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS outbox_select ON openbanking.outbox;
CREATE POLICY outbox_select ON openbanking.outbox FOR SELECT
    USING (sentin8_context_initialized() AND env_id = sentin8_current_env_id());
DROP POLICY IF EXISTS outbox_insert ON openbanking.outbox;
CREATE POLICY outbox_insert ON openbanking.outbox FOR INSERT
    WITH CHECK (sentin8_context_initialized() AND env_id = sentin8_current_env_id());
DROP POLICY IF EXISTS outbox_update ON openbanking.outbox;
CREATE POLICY outbox_update ON openbanking.outbox FOR UPDATE
    USING (sentin8_context_initialized() AND env_id = sentin8_current_env_id())
    WITH CHECK (sentin8_context_initialized() AND env_id = sentin8_current_env_id());

ALTER TABLE openbanking.audit_journal ENABLE ROW LEVEL SECURITY;
ALTER TABLE openbanking.audit_journal FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS audit_journal_dml ON openbanking.audit_journal;
CREATE POLICY audit_journal_dml ON openbanking.audit_journal
    USING (sentin8_context_initialized() AND env_id = sentin8_current_env_id())
    WITH CHECK (sentin8_context_initialized() AND env_id = sentin8_current_env_id());

CREATE OR REPLACE FUNCTION openbanking.openbanking_notify_outbox() RETURNS TRIGGER
LANGUAGE plpgsql AS $fn$
BEGIN
    PERFORM pg_notify('openbanking_outbox_changed', NEW.id::text);
    RETURN NEW;
END;
$fn$;

DROP TRIGGER IF EXISTS openbanking_outbox_notify ON openbanking.outbox;
CREATE TRIGGER openbanking_outbox_notify AFTER INSERT ON openbanking.outbox
    FOR EACH ROW EXECUTE FUNCTION openbanking.openbanking_notify_outbox();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'simul8_openbanking_service') THEN
        EXECUTE 'ALTER ROLE simul8_openbanking_service SET search_path = openbanking, simul8, public';
        EXECUTE 'GRANT USAGE ON SCHEMA openbanking TO simul8_openbanking_service';
        EXECUTE 'GRANT SELECT, INSERT, UPDATE, DELETE ON '
             || 'openbanking.simulators, openbanking.scenarios, openbanking.runs, openbanking.seeds, openbanking.outbox '
             || 'TO simul8_openbanking_service';
        EXECUTE 'GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA openbanking TO simul8_openbanking_service';
        EXECUTE 'GRANT SELECT, INSERT ON openbanking.audit_journal TO simul8_openbanking_service';
        EXECUTE 'GRANT UPDATE (pushed, pushed_at) ON openbanking.audit_journal TO simul8_openbanking_service';
    END IF;
END $$;
