use std::io::{self, Read, Write};
use std::ops::ControlFlow;

mod error;
pub use error::Error;
/// 4 MB
const CHUNK_SIZE: usize = 4 * 1024 * 1024;

pub fn flash<R, W, P>(input: &mut R, output: &mut W, mut report_progress: P) -> Result<u64, Error>
where
    R: Read,
    W: Write,
    P: FnMut(u64) -> ControlFlow<()>,
{
    let mut buffer: Vec<u8> = vec![0; CHUNK_SIZE];
    let mut written = 0u64;

    loop {
        let read = match input.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(Error::Read(e)),
        };
        written += read as u64;

        output.write_all(&buffer[..read]).map_err(Error::Write)?;

        if report_progress(written).is_break() {
            return Err(Error::Cancelled);
        }
    }
    output.flush().map_err(Error::Flush)?;
    Ok(written)
}

#[cfg(test)]
mod flash_tests {
    use super::*;

    fn compare_input(input: &[u8]) {
        let mut output = Vec::new();

        let mut last = 0;

        let progress = |x| {
            last = x;
            ControlFlow::Continue(())
        };

        let flashed = flash(&mut &input[..], &mut output, progress).expect("Flash failed\n");

        assert_eq!(flashed, output.len() as u64);
        assert_eq!(input, output);
        assert_eq!(last, output.len() as u64);
    }

    fn range_to_buf(range: std::ops::Range<usize>) -> Vec<u8> {
        range
            .map(|n| (n * 2 / 3) % 251)
            .map(|n| u8::try_from(n).expect("Infallible due to the modulus operation"))
            .collect::<Vec<_>>()
    }

    #[test]
    fn bigger_than_buf() {
        let buf = range_to_buf(0..CHUNK_SIZE * 3 + 2);
        compare_input(&buf);
    }

    #[test]
    fn empty() {
        compare_input(&[]);
    }

    #[test]
    fn smaller_than_buf() {
        let buf = range_to_buf(0..CHUNK_SIZE / 2 + 23);
        compare_input(&buf);
    }

    #[test]
    fn cancelled_flash() {
        let mut writes = 0;
        let progress = |_| {
            writes += 1;
            if writes < 2 {
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(())
            }
        };
        let input = range_to_buf(0..CHUNK_SIZE * 2 + 1);
        let mut output = Vec::new();

        let reported = flash(&mut &input[..], &mut output, progress);

        assert!(matches!(reported, Err(Error::Cancelled)));
        assert_eq!(writes, 2);
        assert_eq!(output, input[..CHUNK_SIZE * 2]);
    }
}
