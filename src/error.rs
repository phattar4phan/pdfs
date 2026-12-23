use thiserror::Error;

pub type Result<T> = anyhow::Result<T>;

#[derive(Debug, Error)]
pub enum PdfError {
    #[error("libpdfium missing (set PDFIUM_LIB_PATH): {0}")]
    Library(String),
    #[error("connot open pdf: {0}")]
    Open(String),
    #[error("page {0} out of range")]
    Page(usize)
}
