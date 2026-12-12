UPDATE map_nodes
SET level = 1 + ((x / 20 + y / 20) % 10)
WHERE node_type = 'MINE';

INSERT INTO buildings (city_id, type, level)
SELECT c.id, 'HOSPITAL', 1
FROM cities c
WHERE NOT EXISTS (
    SELECT 1
    FROM buildings b
    WHERE b.city_id = c.id
      AND b.type = 'HOSPITAL'
);

ALTER TABLE expeditions
    ADD COLUMN activity_duration_seconds INT NOT NULL DEFAULT 0
        CHECK (activity_duration_seconds >= 0);

UPDATE expeditions
SET activity_duration_seconds = CASE
    WHEN mission_type = 'GATHER' THEN 60
    ELSE 30
END
WHERE activity_duration_seconds = 0;

CREATE TABLE wounded_units (
    id                   BIGSERIAL PRIMARY KEY,
    city_id              BIGINT NOT NULL,
    unit_type            TEXT NOT NULL CHECK (unit_type IN ('SWORD_TU','SPELL_TU','BODY_TU')),
    unit_count           INT NOT NULL CHECK (unit_count > 0),
    recover_at           TIMESTAMPTZ NOT NULL,
    source_expedition_id BIGINT NOT NULL,
    FOREIGN KEY (city_id, unit_type)
        REFERENCES army_units (city_id, unit_type) ON DELETE CASCADE,
    FOREIGN KEY (source_expedition_id, city_id)
        REFERENCES expeditions (id, city_id) ON DELETE CASCADE
);

CREATE INDEX wounded_units_city_recovery_idx
    ON wounded_units (city_id, recover_at, id);

CREATE TABLE mailbox_messages (
    id         BIGSERIAL PRIMARY KEY,
    city_id    BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    category   TEXT NOT NULL CHECK (category IN ('SYSTEM','BATTLE','NOTIFICATION')),
    subject    TEXT NOT NULL CHECK (length(trim(subject)) BETWEEN 1 AND 120),
    body       TEXT NOT NULL CHECK (length(trim(body)) BETWEEN 1 AND 2000),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    read_at    TIMESTAMPTZ
);

CREATE INDEX mailbox_messages_city_category_id_idx
    ON mailbox_messages (city_id, category, id DESC);

CREATE TABLE support_tickets (
    id          BIGSERIAL PRIMARY KEY,
    city_id     BIGINT NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
    subject     TEXT NOT NULL CHECK (length(trim(subject)) BETWEEN 1 AND 120),
    message     TEXT NOT NULL CHECK (length(trim(message)) BETWEEN 1 AND 2000),
    status      TEXT NOT NULL DEFAULT 'OPEN'
                CHECK (status IN ('OPEN','ANSWERED','CLOSED')),
    staff_reply TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX support_tickets_city_id_idx
    ON support_tickets (city_id, id DESC);

INSERT INTO mailbox_messages (city_id, category, subject, body)
SELECT id, 'SYSTEM', 'Bệnh Viện và Hộp Thư đã mở',
       'Bệnh Viện tự động chữa quân bị thương. Hộp thư lưu chiến tích, thông báo và yêu cầu hỗ trợ.'
FROM cities;
