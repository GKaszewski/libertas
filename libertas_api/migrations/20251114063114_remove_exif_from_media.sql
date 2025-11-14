ALTER TABLE media
DROP COLUMN extracted_location,
DROP COLUMN width,
DROP COLUMN height,
DROP COLUMN date_taken;

DROP INDEX IF EXISTS idx_media_date_taken;