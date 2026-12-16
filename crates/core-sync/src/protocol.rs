use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfoDto {
    pub id: String,
    pub workspace_id: String,
    pub short_code: String,
    pub name: String,
    pub platform: String,
    pub is_current: bool,
    pub last_seen_at: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterDeviceRequest {
    pub device_id: String,
    pub name: String,
    pub platform: String,
    pub preferred_short_code: Option<String>,
    pub workspace_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterDeviceResponse {
    pub workspace_id: String,
    pub assigned_short_code: String,
    pub devices: Vec<DeviceInfoDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncChangeDto {
    pub outbox_id: String,
    pub table_name: String,
    pub record_id: String,
    pub operation: String,
    pub payload: serde_json::Value,
    pub base_version: i64,
    pub hlc_timestamp: String,
    pub origin_device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushRequest {
    pub device_id: String,
    pub device_name: String,
    pub platform: String,
    pub changes: Vec<SyncChangeDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushAckItem {
    pub outbox_id: String,
    pub seq: i64,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushResponse {
    pub acks: Vec<PushAckItem>,
    pub server_seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulledEventDto {
    pub seq: i64,
    pub outbox_id: String,
    pub table_name: String,
    pub record_id: String,
    pub operation: String,
    pub payload: serde_json::Value,
    pub base_version: i64,
    pub hlc_timestamp: String,
    pub origin_device_id: String,
    pub origin_device_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullResponse {
    pub events: Vec<PulledEventDto>,
    pub next_cursor: i64,
    pub has_more: bool,
    pub devices: Vec<DeviceInfoDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncConfigDto {
    pub workspace_id: String,
    pub sync_mode: String,
    pub sync_provider: String,
    pub cloud_endpoint: Option<String>,
    pub has_token: bool,
    pub s3_bucket: Option<String>,
    pub s3_region: String,
    pub s3_prefix: String,
    pub s3_access_key: Option<String>,
    pub has_s3_secret_key: bool,
    pub auto_sync_interval_secs: i64,
    pub current_device: DeviceInfoDto,
    pub devices: Vec<DeviceInfoDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSyncConfigInput {
    pub sync_mode: String,
    pub sync_provider: Option<String>,
    pub cloud_endpoint: Option<String>,
    pub sync_token: Option<String>,
    pub keep_existing_token: Option<bool>,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
    pub s3_prefix: Option<String>,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
    pub keep_existing_s3_secret: Option<bool>,
    pub auto_sync_interval_secs: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TestSyncConnectionInput {
    pub sync_provider: Option<String>,
    pub cloud_endpoint: Option<String>,
    pub sync_token: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
    pub s3_prefix: Option<String>,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinWorkspaceInput {
    pub target_workspace_id: String,
    #[serde(default)]
    pub sync_provider: Option<String>,
    pub cloud_endpoint: String,
    #[serde(default)]
    pub sync_token: Option<String>,
    #[serde(default)]
    pub s3_bucket: Option<String>,
    #[serde(default)]
    pub s3_region: Option<String>,
    #[serde(default)]
    pub s3_prefix: Option<String>,
    #[serde(default)]
    pub s3_access_key: Option<String>,
    #[serde(default)]
    pub s3_secret_key: Option<String>,
    #[serde(default)]
    pub auto_sync_interval_secs: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct S3WorkspaceMeta {
    pub workspace_id: String,
    pub name: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct S3BatchFile {
    pub batch_id: String,
    pub workspace_id: String,
    pub origin_device_id: String,
    pub origin_device_name: String,
    pub origin_platform: String,
    pub created_at: i64,
    pub changes: Vec<SyncChangeDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatusDto {
    pub sync_mode: String,
    pub is_syncing: bool,
    pub pending_count: i64,
    pub open_conflicts_count: i64,
    pub last_successful_sync_at: Option<i64>,
    pub last_error: Option<String>,
    pub current_device_name: String,
    pub current_device_short_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncConflictDto {
    pub id: String,
    pub table_name: String,
    pub record_id: String,
    pub local_payload_json: String,
    pub remote_payload_json: String,
    pub local_hlc: String,
    pub remote_hlc: String,
    pub conflict_reason: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRunReport {
    pub pushed: usize,
    pub pulled: usize,
    pub conflicts: usize,
    pub blobs_uploaded: usize,
    pub blobs_downloaded: usize,
    pub status: SyncStatusDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteWorkspaceSummaryDto {
    pub workspace_id: String,
    pub name: String,
    pub device_count: usize,
    pub updated_at: i64,
}
