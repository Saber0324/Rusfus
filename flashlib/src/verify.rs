use crate::CHUNK_SIZE;
use crate::error::Error;
use std::io::Read;
use std::ops::ControlFlow;

/// Verifies that the `target` matches the `image`.
///
/// Expects both readers to be positioned at their start.
/// On a real drive the caller should [`sync_all`](std::fs::File::sync_all) before verifying it.
/// After syncing, reads might still come from the OS cache,
/// so a successful result does not yet guarantee the data on the physical drive.
///
/// `len` should be the value returned by [`flash`](crate::flash()).
/// Compares only the first `len` bytes of both readers, any data past `len` is ignored.
///
/// `progress` receives the total bytes verified so far.
/// It's called after each chunk is verified and returning [`ControlFlow::Break`] cancels the
/// verification.
///
/// Cancelling on the last chunk returns [`Error::Cancelled`] even if everything has already
/// been verified.
///
/// # Errors
/// - Returns [`Error::TargetRead`] when it fails to read the `target` or it is shorter than `len`.
/// - Returns [`Error::ImageRead`] when it fails to read the `image` or it is shorter than `len`.
/// - Returns [`Error::Mismatch`] when the bytes are not equal. It includes the offset where the failing chunk starts.
/// - Returns [`Error::Cancelled`] if the caller interrupts it through `progress`.
pub fn verify<T, I, P>(
    image: &mut I,
    target: &mut T,
    len: u64,
    mut progress: P,
) -> Result<(), Error>
where
    P: FnMut(u64) -> ControlFlow<()>,
    T: Read,
    I: Read,
{
    let mut verified = 0u64;
    let mut target_buffer = vec![0u8; CHUNK_SIZE];
    let mut image_buffer = vec![0u8; CHUNK_SIZE];

    while verified < len {
        let left = len - verified;
        let to_compare = usize::try_from(
            left.min(u64::try_from(CHUNK_SIZE).expect("Infallible, CHUNK_SIZE fits u64")),
        )
        .expect("Infallible");

        let target_buf = &mut target_buffer[..to_compare];
        target.read_exact(target_buf).map_err(Error::TargetRead)?;

        let img_buf = &mut image_buffer[..to_compare];
        image.read_exact(img_buf).map_err(Error::ImageRead)?;

        if target_buf != img_buf {
            return Err(Error::Mismatch(verified));
        }

        verified += u64::try_from(to_compare).expect("Infallible");

        if progress(verified).is_break() {
            return Err(Error::Cancelled);
        }
    }
    Ok(())
}

#[cfg(test)]
mod verify_tests {
    use super::*;
    use crate::range_to_buf;
    use std::io;

    #[test]
    fn ok_on_equal() {
        let size = CHUNK_SIZE * 2 + 3824;
        let img = range_to_buf(0..size);
        let target = range_to_buf(0..size);

        let progress = |_| ControlFlow::Continue(());

        let reported = verify(&mut &img[..], &mut &target[..], size as u64, progress);

        assert!(matches!(reported, Ok(())));
    }

    #[test]
    fn mismatch_on_single_byte() {
        let size = CHUNK_SIZE + 23821;
        let img = range_to_buf(0..size);
        let mut target = range_to_buf(0..size);
        target[size - 1] = 1;

        let progress = |_| ControlFlow::Continue(());

        let reported = verify(&mut &img[..], &mut &target[..], size as u64, progress)
            .expect_err("Always error");

        let size = CHUNK_SIZE as u64;
        assert!(matches!(reported, Error::Mismatch(s) if s == size));
    }

    #[test]
    fn target_read_err_on_one_byte_short() {
        let size = CHUNK_SIZE * 2 + 8218;
        let img = range_to_buf(0..size);
        let target = range_to_buf(0..size - 1);

        let progress = |_| ControlFlow::Continue(());

        let reported = verify(&mut &img[..], &mut &target[..], size as u64, progress)
            .expect_err("Always error");

        assert!(
            matches!(reported, Error::TargetRead(e) if e.kind() == io::ErrorKind::UnexpectedEof)
        );
    }

    #[test]
    fn ok_on_extra_target_size() {
        let size = CHUNK_SIZE * 2 + 231;
        let img = range_to_buf(0..size);
        let target = range_to_buf(0..size * 2);

        let progress = |_| ControlFlow::Continue(());

        let reported = verify(&mut &img[..], &mut &target[..], size as u64, progress);

        assert!(matches!(reported, Ok(())));
    }

    #[test]
    fn cancelled_on_first_chunk() {
        let size = CHUNK_SIZE * 2 + 67;
        let img = range_to_buf(0..size);
        let target = range_to_buf(0..size);

        let mut verified_chunks = 0;
        let progress = |_| {
            verified_chunks += 1;
            if verified_chunks == 1 {
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        };

        let reported = verify(&mut &img[..], &mut &target[..], size as u64, progress);

        assert!(matches!(reported, Err(Error::Cancelled)));
        assert_eq!(verified_chunks, 1);
    }
}
