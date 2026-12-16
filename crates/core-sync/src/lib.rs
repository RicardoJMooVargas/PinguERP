pub mod devices;
pub mod engine;
pub mod protocol;
pub mod s3;
pub mod snapshot;

pub use devices::{
    get_sync_config, list_devices, rename_current_device, update_sync_config, DeviceError,
    RawSyncCredentials,
};
pub use engine::{
    download_document_file_now, get_sync_status, join_cloud_workspace,
    join_cloud_workspace_with_input, list_open_conflicts, list_s3_workspaces, resolve_conflict,
    sync_now, test_connection, test_connection_with_input, upload_document_file_now, SyncError,
};
pub use protocol::{
    DeviceInfoDto, JoinWorkspaceInput, PullResponse, PulledEventDto, PushAckItem, PushRequest,
    PushResponse, RegisterDeviceRequest, RegisterDeviceResponse, RemoteWorkspaceSummaryDto,
    S3BatchFile, S3WorkspaceMeta, SyncChangeDto, SyncConfigDto, SyncConflictDto, SyncRunReport,
    SyncStatusDto, TestSyncConnectionInput, UpdateSyncConfigInput,
};
pub use s3::{normalize_s3_prefix, validate_s3_config, S3Client, S3Config};
pub use snapshot::{
    apply_remote_event, enqueue_full_workspace, extract_document_file_ref, extract_image_filename,
    read_canonical_record, ApplyOutcome, SnapshotError,
};
