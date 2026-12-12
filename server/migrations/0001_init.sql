CREATE TABLE players (
    id            BIGSERIAL PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE cities (
    id         BIGSERIAL PRIMARY KEY,
    player_id  BIGINT NOT NULL UNIQUE REFERENCES players(id),
    x          INT NOT NULL,
    y          INT NOT NULL,
    UNIQUE (x, y)
);

CREATE TABLE resources (
    id            BIGSERIAL PRIMARY KEY,
    city_id       BIGINT NOT NULL REFERENCES cities(id),
    type          TEXT NOT NULL CHECK (type IN
                  ('LINH_COC','LINH_MOC','QUANG_THIET','LINH_THACH','TINH_THE')),
    amount        DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (amount >= 0),
    rate_per_hour DOUBLE PRECISION NOT NULL DEFAULT 0,
    last_updated  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (city_id, type)
);

CREATE TABLE buildings (
    id                BIGSERIAL PRIMARY KEY,
    city_id           BIGINT NOT NULL REFERENCES cities(id),
    type              TEXT NOT NULL,
    level             INT NOT NULL DEFAULT 1,
    upgrade_finish_at TIMESTAMPTZ
);

CREATE TABLE market_listings (
    id             BIGSERIAL PRIMARY KEY,
    seller_city_id BIGINT NOT NULL REFERENCES cities(id),
    resource_type  TEXT NOT NULL CHECK (resource_type IN ('QUANG_THIET','TINH_THE')),
    quantity       BIGINT NOT NULL CHECK (quantity > 0),
    price_per_unit BIGINT NOT NULL CHECK (price_per_unit > 0),
    status         TEXT NOT NULL DEFAULT 'ACTIVE'
                   CHECK (status IN ('ACTIVE','SOLD','CANCELLED')),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);