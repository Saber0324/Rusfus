mod error;
mod flash;
mod verify;

pub use error::Error;
pub use flash::flash;
pub use verify::verify;
/// 4 MB
pub const CHUNK_SIZE: usize = 4 * 1024 * 1024;

pub fn range_to_buf(range: std::ops::Range<usize>) -> Vec<u8> {
    range
        .map(|n| (n * 2 / 3) % 251)
        .map(|n| u8::try_from(n).expect("Infallible due to the modulus operation"))
        .collect::<Vec<_>>()
}
