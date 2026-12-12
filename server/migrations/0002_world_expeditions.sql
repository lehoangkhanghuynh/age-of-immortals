CREATE TABLE army_units (
    city_id         BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    unit_type       TEXT NOT NULL CHECK (unit_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    available_count INT NOT NULL DEFAULT 0 CHECK (available_count >= 0),
    PRIMARY KEY (city_id, unit_type)
);

CREATE TABLE map_nodes (
    id             BIGSERIAL PRIMARY KEY,
    x              INT NOT NULL CHECK (x >= 0 AND x < 200),
    y              INT NOT NULL CHECK (y >= 0 AND y < 200),
    node_type      TEXT NOT NULL CHECK (node_type IN ('MINE','BEAST')),
    resource_type  TEXT,
    beast_type     TEXT CHECK (beast_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    level          INT NOT NULL DEFAULT 1 CHECK (level BETWEEN 1 AND 10),
    amount         DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (amount >= 0),
    max_amount     DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (max_amount >= 0),
    regen_per_hour DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (regen_per_hour >= 0),
    last_updated   TIMESTAMPTZ NOT NULL DEFAULT now(),
    available_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (x, y),
    CHECK (
        (node_type = 'MINE'
            AND resource_type IS NOT NULL
            AND resource_type IN ('QUANG_THIET','LINH_THACH')
            AND beast_type IS NULL
            AND max_amount > 0
            AND amount <= max_amount)
        OR
        (node_type = 'BEAST'
            AND resource_type IS NULL
            AND beast_type IS NOT NULL
            AND amount = 0
            AND max_amount = 0
            AND regen_per_hour = 0)
    )
);

CREATE TABLE expeditions (
    id             BIGSERIAL PRIMARY KEY,
    city_id        BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    node_id        BIGINT NOT NULL REFERENCES map_nodes(id),
    mission_type   TEXT NOT NULL CHECK (mission_type IN ('GATHER','HUNT')),
    status         TEXT NOT NULL DEFAULT 'IN_PROGRESS'
                   CHECK (status IN ('IN_PROGRESS','CLAIMED')),
    resource_type  TEXT CHECK (resource_type IN ('QUANG_THIET','LINH_THACH','TINH_THE')),
    resource_amount DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (resource_amount >= 0),
    success        BOOLEAN NOT NULL,
    launched_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    arrive_at      TIMESTAMPTZ NOT NULL,
    return_at      TIMESTAMPTZ NOT NULL,
    claimed_at     TIMESTAMPTZ,
    UNIQUE (id, city_id),
    CHECK (arrive_at >= launched_at AND return_at >= arrive_at),
    CHECK (
        (mission_type = 'GATHER'
            AND success
            AND resource_type IS NOT NULL
            AND resource_type IN ('QUANG_THIET','LINH_THACH')
            AND resource_amount > 0)
        OR
        (mission_type = 'HUNT'
            AND ((success AND resource_type IS NOT NULL
                  AND resource_type = 'TINH_THE' AND resource_amount > 0)
                 OR (NOT success AND resource_type IS NULL AND resource_amount = 0)))
    ),
    CHECK (
        (status = 'IN_PROGRESS' AND claimed_at IS NULL)
        OR (status = 'CLAIMED' AND claimed_at IS NOT NULL)
    )
);

CREATE INDEX expeditions_city_status_id_idx ON expeditions (city_id, status, id DESC);

CREATE TABLE expedition_units (
    expedition_id BIGINT NOT NULL,
    city_id       BIGINT NOT NULL,
    unit_type     TEXT NOT NULL,
    unit_count    INT NOT NULL CHECK (unit_count > 0),
    PRIMARY KEY (expedition_id, unit_type),
    FOREIGN KEY (expedition_id, city_id)
        REFERENCES expeditions(id, city_id) ON DELETE CASCADE,
    FOREIGN KEY (city_id, unit_type)
        REFERENCES army_units(city_id, unit_type)
);
