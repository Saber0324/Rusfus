use std::io::{self, Read, Write};

mod error;
pub use error::Error;
/// 4 MB
const BUF_SIZE: usize = 4 * 1024 * 1024;

pub fn flash<R, W, P>(input: &mut R, output: &mut W, mut report_progress: P) -> Result<u64, Error>
where
    R: Read,
    W: Write,
    P: FnMut(u64),
{
    let mut buffer: Vec<u8> = vec![0; BUF_SIZE];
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
        report_progress(written);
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
        let buf = range_to_buf(0..BUF_SIZE * 3 + 2);
        compare_input(&buf);
    }

    #[test]
    fn empty() {
        compare_input(&[]);
    }

    #[test]
    fn smaller_than_buf() {
        let buf = range_to_buf(0..BUF_SIZE / 2 + 23);
        compare_input(&buf);
    }
}

#[cfg(test)]
mod error_tests {
    use super::*;
    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Failed to read",
            ))
        }
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Failed to write",
            ))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailingFlusher;

    impl Write for FailingFlusher {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Failed to flush",
            ))
        }
    }

    fn fake_run<R: Read, W: Write>(mut input: R, mut output: W) -> Result<u64, super::Error> {
        let progress = |_| {};
        flash(&mut input, &mut output, progress)
    }

    #[test]
    fn bad_read() {
        let output: &mut [u8] = &mut [];
        let reported = fake_run(FailingReader, output);

        assert!(matches!(reported, Err(super::Error::Read(_))));
    }

    #[test]
    fn bad_write() {
        let reported = fake_run(&[0u8] as &[u8], FailingWriter);

        assert!(matches!(reported, Err(super::Error::Write(_))));
    }

    #[test]
    fn bad_flush() {
        let repoted = fake_run(&[0u8] as &[u8], FailingFlusher);

        assert!(matches!(repoted, Err(super::Error::Flush(_))));
    }
}
