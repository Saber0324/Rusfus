use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Failed to flush the writer")]
    Flush(#[source] io::Error),

    #[error("Failed to write to buffer")]
    Write(#[source] io::Error),

    #[error("Failed to read from the buffer")]
    Read(#[source] io::Error),
}
