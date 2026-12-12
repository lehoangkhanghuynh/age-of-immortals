CREATE INDEX market_listings_active_resource_created_idx
    ON market_listings (resource_type, created_at DESC, id DESC)
    WHERE status = 'ACTIVE';

CREATE TABLE market_transactions (
    id             BIGSERIAL PRIMARY KEY,
    listing_id     BIGINT NOT NULL REFERENCES market_listings(id),
    seller_city_id BIGINT NOT NULL REFERENCES cities(id),
    buyer_city_id  BIGINT NOT NULL REFERENCES cities(id),
    resource_type  TEXT NOT NULL CHECK (resource_type IN ('QUANG_THIET','TINH_THE')),
    quantity       BIGINT NOT NULL CHECK (quantity > 0),
    price_per_unit BIGINT NOT NULL CHECK (price_per_unit > 0),
    total_price    BIGINT NOT NULL CHECK (total_price > 0),
    fee_amount     DOUBLE PRECISION NOT NULL CHECK (fee_amount >= 0),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (seller_city_id <> buyer_city_id),
    UNIQUE (listing_id)
);

CREATE INDEX market_transactions_created_at_idx ON market_transactions (created_at DESC);
