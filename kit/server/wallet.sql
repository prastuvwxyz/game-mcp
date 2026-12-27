-- The wallet of kit/server/wallet.rs in PostgreSQL. The service decides; the tables only keep. Guide: wallet.
-- Amounts are whole gems and whole rupiah (or cents), never fractions.

CREATE TABLE wallet_entries (
  id          uuid PRIMARY KEY,
  created_at  timestamptz NOT NULL,
  player_id   uuid NOT NULL,
  purse       text NOT NULL,   -- PAID | FREE
  amount      bigint NOT NULL, -- in is above zero, out is below
  reason      text NOT NULL,   -- PURCHASE | AD_REWARD | QUEST | SPEND | REFUND
  reference   text NOT NULL,   -- the order, the quest, the thing
  act_key     text NOT NULL    -- the act this line belongs to
);
-- Balance and history of one player. Lines are only added: no UPDATE, no DELETE.
CREATE INDEX wallet_entries_player ON wallet_entries (player_id, purse, created_at);

-- One row for each act that went through: a second arrival finds it.
CREATE TABLE wallet_acts (
  act_key     text PRIMARY KEY, -- give:<ad view> | buy:<player>:<wish> | paid:<order> | refund:<order>
  created_at  timestamptz NOT NULL,
  content     text NOT NULL     -- what was asked; the same key with other content is an alarm
);

-- The sum of the entries, changed in the same transaction. A nightly job compares.
CREATE TABLE wallet_balances (
  player_id   uuid NOT NULL,
  purse       text NOT NULL,   -- PAID | FREE
  updated_at  timestamptz NOT NULL,
  amount      bigint NOT NULL, -- paid gems may be below zero after a refund
  PRIMARY KEY (player_id, purse)
);

CREATE TABLE orders (
  id          uuid PRIMARY KEY,
  created_at  timestamptz NOT NULL,
  updated_at  timestamptz NOT NULL,
  paid_at     timestamptz,
  refunded_at timestamptz,
  player_id   uuid NOT NULL,
  product     text NOT NULL,
  price       bigint NOT NULL,
  currency    text NOT NULL,   -- IDR | USD
  gems        bigint NOT NULL,
  state       text NOT NULL,   -- OPEN | PAID | REFUNDED
  provider    text NOT NULL,   -- GOOGLE | APPLE | GATEWAY
  receipt     text             -- purchaseToken, transaction id, payment id
);
-- One receipt pays one order, also when another player sends it.
CREATE UNIQUE INDEX orders_receipt ON orders (provider, receipt);
-- The job that asks the provider about orders without an answer.
CREATE INDEX orders_open ON orders (created_at) WHERE state = 'OPEN';

CREATE TABLE owned_things (
  player_id   uuid NOT NULL,
  thing       text NOT NULL,
  created_at  timestamptz NOT NULL,
  PRIMARY KEY (player_id, thing)
);

-- Every message of the provider as it came, before anything is done with it.
CREATE TABLE payment_messages (
  id          uuid PRIMARY KEY,
  created_at  timestamptz NOT NULL,
  handled_at  timestamptz,
  provider    text NOT NULL,   -- GOOGLE | APPLE | GATEWAY
  body        text NOT NULL
);

-- One purchase with gems, in one transaction. $1 player, $2 thing, $3 act key, $4 content.
--   BEGIN;
--   INSERT INTO wallet_balances ... ON CONFLICT DO NOTHING;                                  -- both rows exist
--   SELECT purse, amount FROM wallet_balances WHERE player_id = $1 ORDER BY purse FOR UPDATE; -- others wait here
--   INSERT INTO wallet_acts (act_key, created_at, content) VALUES ($3, now(), $4) ON CONFLICT DO NOTHING;
--   -- no row was added: read content. The same: COMMIT and answer as the first time. Another: refuse.
--   -- the service decides with kit/server/wallet.rs what to take from which purse; not enough: ROLLBACK
--   INSERT INTO wallet_entries ...; UPDATE wallet_balances ...; INSERT INTO owned_things ...;
--   COMMIT;
-- A payment locks its order first: SELECT * FROM orders WHERE id = $1 FOR UPDATE.
