-- 004 — Devices subscribed to push notifications.
--
-- One row per browser subscription (`PushSubscription`): the push service
-- URL the server posts to and the browser's keys that encrypt the message.
-- The endpoint is unique: subscribing the same device again updates its row,
-- also when another user signs in on it. Deleting a user deletes their
-- devices.
--
-- Backward compatible: only a new table, which the previous binary ignores.
-- Applied automatically at startup (see src/migraciones.rs), inside a
-- transaction that also sets `PRAGMA user_version = 4`.

CREATE TABLE suscripciones_push (
    id_suscripcion INTEGER PRIMARY KEY AUTOINCREMENT,
    id_usuario INTEGER NOT NULL REFERENCES usuarios(id_usuario) ON DELETE CASCADE,
    endpoint TEXT NOT NULL UNIQUE,
    p256dh TEXT NOT NULL,
    auth TEXT NOT NULL,
    creada_en TEXT NOT NULL DEFAULT (datetime('now'))
);
