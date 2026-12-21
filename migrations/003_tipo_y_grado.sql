-- 003 — Students and teachers cannot be mixed up.
--
-- A teacher (`tipo = 'profesor'`) has no grade; a student needs one. The
-- CHECK of 002 only validates the value of `tipo`, and adding a CHECK that
-- spans two columns would mean rebuilding the table in SQLite, so triggers
-- enforce it instead.
--
-- Only new rows and changes to `tipo` or `id_grado` are checked: existing
-- rows are left as they are, so this migration cannot fail on old data, and an
-- old student without a grade can still be renamed or deactivated.
--
-- Backward compatible: the previous binary always writes valid combinations.
-- Applied automatically at startup (see src/migraciones.rs), inside a
-- transaction that also sets `PRAGMA user_version = 3`.

CREATE TRIGGER estudiantes_tipo_grado_al_insertar
BEFORE INSERT ON estudiantes
BEGIN
    SELECT RAISE(ABORT, 'estudiantes: a teacher has no grade')
    WHERE NEW.tipo = 'profesor' AND NEW.id_grado IS NOT NULL;
    SELECT RAISE(ABORT, 'estudiantes: a student needs a grade')
    WHERE NEW.tipo = 'estudiante' AND NEW.id_grado IS NULL;
END;

CREATE TRIGGER estudiantes_tipo_grado_al_actualizar
BEFORE UPDATE OF tipo, id_grado ON estudiantes
BEGIN
    SELECT RAISE(ABORT, 'estudiantes: a teacher has no grade')
    WHERE NEW.tipo = 'profesor' AND NEW.id_grado IS NOT NULL;
    SELECT RAISE(ABORT, 'estudiantes: a student needs a grade')
    WHERE NEW.tipo = 'estudiante' AND NEW.id_grado IS NULL;
END;
