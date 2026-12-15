-- Migration 0002: Document image attachment references (files stored in local attachments/ folder)
ALTER TABLE quotations ADD COLUMN image_path TEXT;
ALTER TABLE sales ADD COLUMN image_path TEXT;
