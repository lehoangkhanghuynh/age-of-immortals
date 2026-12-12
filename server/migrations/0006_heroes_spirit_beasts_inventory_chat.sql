INSERT INTO buildings (city_id, type, level)
SELECT c.id, 'RECRUITMENT_TOWER', 1
FROM cities c
WHERE NOT EXISTS (
    SELECT 1
    FROM buildings b
    WHERE b.city_id = c.id
      AND b.type = 'RECRUITMENT_TOWER'
);

CREATE TABLE city_heroes (
    id         BIGSERIAL PRIMARY KEY,
    city_id    BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    hero_type  TEXT NOT NULL CHECK (hero_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    level      INT NOT NULL DEFAULT 1 CHECK (level BETWEEN 1 AND 10),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (id, city_id)
);

CREATE INDEX city_heroes_city_id_id_idx ON city_heroes (city_id, id);

CREATE TABLE city_spirit_beasts (
    id         BIGSERIAL PRIMARY KEY,
    city_id    BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    beast_type TEXT NOT NULL CHECK (beast_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    level      INT NOT NULL CHECK (level BETWEEN 1 AND 10),
    captured_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (id, city_id)
);

CREATE INDEX city_spirit_beasts_city_id_id_idx
    ON city_spirit_beasts (city_id, id);

ALTER TABLE expeditions
    ADD COLUMN hero_id BIGINT,
    ADD COLUMN spirit_beast_id BIGINT,
    ADD CONSTRAINT expeditions_hero_city_fk
        FOREIGN KEY (hero_id, city_id)
        REFERENCES city_heroes (id, city_id),
    ADD CONSTRAINT expeditions_spirit_beast_city_fk
        FOREIGN KEY (spirit_beast_id, city_id)
        REFERENCES city_spirit_beasts (id, city_id);

CREATE INDEX expeditions_hero_active_idx
    ON expeditions (hero_id)
    WHERE status = 'IN_PROGRESS' AND hero_id IS NOT NULL;

CREATE INDEX expeditions_spirit_beast_active_idx
    ON expeditions (spirit_beast_id)
    WHERE status = 'IN_PROGRESS' AND spirit_beast_id IS NOT NULL;

CREATE TABLE inventory_items (
    city_id    BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    item_type  TEXT NOT NULL CHECK (item_type IN ('YEU_DAN')),
    quantity   BIGINT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (city_id, item_type)
);

CREATE TABLE global_chat_messages (
    id         BIGSERIAL PRIMARY KEY,
    player_id  BIGINT NOT NULL REFERENCES players(id) ON DELETE CASCADE,
    message    TEXT NOT NULL CHECK (length(trim(message)) BETWEEN 1 AND 300),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX global_chat_messages_id_desc_idx
    ON global_chat_messages (id DESC);
