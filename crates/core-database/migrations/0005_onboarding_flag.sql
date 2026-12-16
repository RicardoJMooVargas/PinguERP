-- Migration 0005: Track first-run quick-start onboarding completion per local device
ALTER TABLE workspaces ADD COLUMN onboarding_completed INTEGER NOT NULL DEFAULT 1;
