use pingu_catalog::CatalogError;
use pingu_contacts::ContactError;
use pingu_database::DbError;
use pingu_files::FileError;
use pingu_quotations::QuotationError;
use pingu_sales::SaleError;
use pingu_settings::SettingsError;
use pingu_tasks::TaskError;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Db(#[from] DbError),
    #[error("{0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("{0}")]
    Settings(#[from] SettingsError),
    #[error("{0}")]
    Contact(#[from] ContactError),
    #[error("{0}")]
    Catalog(#[from] CatalogError),
    #[error("{0}")]
    Quotation(#[from] QuotationError),
    #[error("{0}")]
    Sale(#[from] SaleError),
    #[error("{0}")]
    Task(#[from] TaskError),
    #[error("{0}")]
    Sync(#[from] pingu_sync::SyncError),
    #[error("{0}")]
    Device(#[from] pingu_sync::DeviceError),
    #[error("{0}")]
    File(#[from] FileError),
    #[error("{0}")]
    Message(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
