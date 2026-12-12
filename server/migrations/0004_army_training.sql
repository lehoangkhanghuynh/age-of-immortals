CREATE TABLE army_training (
    id         BIGSERIAL PRIMARY KEY,
    city_id    BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    unit_type  TEXT NOT NULL CHECK (unit_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    unit_count INT NOT NULL CHECK (unit_count > 0 AND unit_count <= 100),
    status     TEXT NOT NULL DEFAULT 'IN_PROGRESS'
               CHECK (status IN ('IN_PROGRESS','CLAIMED')),
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finish_at  TIMESTAMPTZ NOT NULL,
    claimed_at TIMESTAMPTZ,
    CHECK (finish_at >= started_at),
    CHECK (
        (status = 'IN_PROGRESS' AND claimed_at IS NULL)
        OR (status = 'CLAIMED' AND claimed_at IS NOT NULL)
    )
);

CREATE UNIQUE INDEX army_training_one_active_per_city_idx
    ON army_training (city_id)
    WHERE status = 'IN_PROGRESS';

CREATE INDEX army_training_city_status_id_idx
    ON army_training (city_id, status, id DESC);
