-- 002 — Teachers buy on credit like students.
--
-- `tipo` tells students and teachers apart. Teachers have no grade
-- (`id_grado` NULL). Every existing row stays a student.
--
-- Backward compatible: the previous binary ignores the new column and its
-- inserts get the default, so a rollback keeps working.
-- Applied automatically at startup (see src/migraciones.rs), inside a
-- transaction that also sets `PRAGMA user_version = 2`.

ALTER TABLE estudiantes
    ADD COLUMN tipo TEXT NOT NULL DEFAULT 'estudiante'
    CHECK (tipo IN ('estudiante', 'profesor'));

CREATE INDEX IF NOT EXISTS idx_estudiantes_tipo ON estudiantes(tipo) WHERE tipo = 'profesor';
