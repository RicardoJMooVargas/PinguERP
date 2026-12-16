-- Migration 0004: Direct S3-compatible bucket sync configuration
ALTER TABLE workspaces ADD COLUMN sync_provider TEXT NOT NULL DEFAULT 'gateway';
ALTER TABLE workspaces ADD COLUMN s3_bucket TEXT;
ALTER TABLE workspaces ADD COLUMN s3_region TEXT NOT NULL DEFAULT 'auto';
ALTER TABLE workspaces ADD COLUMN s3_prefix TEXT NOT NULL DEFAULT 'pingu-sync';
ALTER TABLE workspaces ADD COLUMN s3_access_key TEXT;
ALTER TABLE workspaces ADD COLUMN s3_secret_key TEXT;
