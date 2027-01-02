use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Failed to flush the writer")]
    Flush(#[source] io::Error),

    #[error("Failed to write to target")]
    TargetWrite(#[source] io::Error),

    #[error("Failed to read from the image")]
    ImageRead(#[source] io::Error),

    #[error("Failed to read from the target")]
    TargetRead(#[source] io::Error),

    #[error("Process cancelled by caller")]
    Cancelled,

    #[error("Mismatch in contents at offset: {0}")]
    Mismatch(u64),
}

#[cfg(test)]
mod error_tests {
    use super::*;
    use crate::flash;
    use std::io::{Read, Write};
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
        let progress = |_| std::ops::ControlFlow::Continue(());
        flash(&mut input, &mut output, progress)
    }

    #[test]
    fn bad_read() {
        let output: &mut [u8] = &mut [];
        let reported = fake_run(FailingReader, output);

        assert!(matches!(reported, Err(super::Error::ImageRead(_))));
    }

    #[test]
    fn bad_write() {
        let reported = fake_run(&[0u8] as &[u8], FailingWriter);

        assert!(matches!(reported, Err(super::Error::TargetWrite(_))));
    }

    #[test]
    fn bad_flush() {
        let repoted = fake_run(&[0u8] as &[u8], FailingFlusher);

        assert!(matches!(repoted, Err(super::Error::Flush(_))));
    }
}
