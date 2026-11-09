-- Disposable PostgreSQL 17 fixtures. The service role models a trusted publisher.
BEGIN;
SET LOCAL ROLE service_role;
INSERT INTO public.brain_public_releases
    (release_id, revision, state, signer_key_id, manifest_bytes, manifest_sha256,
     signature_ed25519, reviewed_at, published_at, revoked_at)
SELECT state, 1, state, 'test-key', decode('01','hex'), repeat('0',64),
       decode(repeat('00',64),'hex'), now(),
       CASE WHEN state <> 'draft' THEN now() END,
       CASE WHEN state = 'revoked' THEN now() END
FROM (VALUES ('draft'), ('published'), ('revoked')) AS r(state);

INSERT INTO public.brain_public_entries
    (release_id, revision, item_id, topic, keywords, explanation, source_url, source_title,
     license, review_state, content_sha256, reviewed_at)
SELECT r.release_id, 1, e.state, 'topic', 'word', 'fixture', 'https://example.org', 'source',
       'CC0-1.0', e.state, repeat('0',64), now()
FROM public.brain_public_releases r
CROSS JOIN (VALUES ('approved'), ('pending'), ('revoked')) AS e(state);

RESET ROLE;
CREATE FUNCTION pg_temp.assert_client_visibility() RETURNS void
LANGUAGE plpgsql SECURITY INVOKER AS $$
DECLARE
    table_name text;
BEGIN
    IF (SELECT array_agg(release_id ORDER BY release_id) FROM public.brain_public_releases)
        IS DISTINCT FROM ARRAY['published','revoked']::text[] THEN
        RAISE EXCEPTION 'Unexpected release visibility for %', current_user;
    END IF;
    IF (SELECT array_agg(release_id || '/' || item_id ORDER BY release_id, item_id)
        FROM public.brain_public_entries) IS DISTINCT FROM ARRAY['published/approved']::text[] THEN
        RAISE EXCEPTION 'Unexpected entry visibility for %', current_user;
    END IF;
    FOREACH table_name IN ARRAY ARRAY['public.brain_public_entries','public.brain_public_releases'] LOOP
        IF has_table_privilege(current_user, table_name, 'INSERT, UPDATE, DELETE, TRUNCATE') THEN
            RAISE EXCEPTION 'Unexpected write privileges for % on %', current_user, table_name;
        END IF;
    END LOOP;
END;
$$;
SET LOCAL ROLE anon;
SELECT pg_temp.assert_client_visibility();
SET LOCAL ROLE authenticated;
SELECT pg_temp.assert_client_visibility();
ROLLBACK;
