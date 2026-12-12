CREATE TABLE city_research (
    city_id       BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    research_type TEXT NOT NULL CHECK (research_type IN ('GATHERING','MILITARY')),
    level         INT NOT NULL DEFAULT 0 CHECK (level BETWEEN 0 AND 10),
    PRIMARY KEY (city_id, research_type)
);

INSERT INTO city_research (city_id, research_type, level)
SELECT c.id, r.research_type, 0
FROM cities c
CROSS JOIN (VALUES ('GATHERING'), ('MILITARY')) AS r(research_type)
WHERE NOT EXISTS (
    SELECT 1
    FROM city_research existing
    WHERE existing.city_id = c.id
      AND existing.research_type = r.research_type
);

CREATE TABLE research_queue (
    id            BIGSERIAL PRIMARY KEY,
    city_id       BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    research_type TEXT NOT NULL CHECK (research_type IN ('GATHERING','MILITARY')),
    target_level  INT NOT NULL CHECK (target_level BETWEEN 1 AND 10),
    status        TEXT NOT NULL DEFAULT 'IN_PROGRESS'
                  CHECK (status IN ('IN_PROGRESS','CLAIMED')),
    started_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    finish_at     TIMESTAMPTZ NOT NULL,
    claimed_at    TIMESTAMPTZ,
    CHECK (finish_at >= started_at),
    CHECK (
        (status = 'IN_PROGRESS' AND claimed_at IS NULL)
        OR (status = 'CLAIMED' AND claimed_at IS NOT NULL)
    )
);

CREATE UNIQUE INDEX research_queue_one_active_per_city_idx
    ON research_queue (city_id)
    WHERE status = 'IN_PROGRESS';

CREATE INDEX research_queue_city_status_id_idx
    ON research_queue (city_id, status, id DESC);

INSERT INTO buildings (city_id, type, level)
SELECT c.id, b.building_type, 1
FROM cities c
CROSS JOIN (
    VALUES ('SWORD_HALL'), ('SPELL_HALL'), ('BODY_HALL'), ('RESEARCH_HALL')
) AS b(building_type)
WHERE NOT EXISTS (
    SELECT 1
    FROM buildings existing
    WHERE existing.city_id = c.id
      AND existing.type = b.building_type
);
