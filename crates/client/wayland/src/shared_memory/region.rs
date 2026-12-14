use std::{ffi::c_void, num::NonZeroUsize, os::fd::OwnedFd, sync::Arc};

use rustix::mm::{MapFlags, MremapFlags, ProtFlags};

/// Shared memory mapped region to an in-memory file that has been sent to the server using
/// [`cosplay_protocols_wayland::wl_shm::CreatePool`].
///
/// Drop implementation calls `munmap`.
#[derive(Debug)]
pub(crate) struct ShmRegion {
    wide_ptr: ShmPointer,
    // For resizing.
    fd: Arc<OwnedFd>,
}

#[derive(Debug)]
struct ShmPointer {
    ptr: *mut c_void,
    len: usize,
}

impl Drop for ShmPointer {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` is aligned, exclusively owned, and has a page size of `self.len()`.
        let munmap_result = unsafe { rustix::mm::munmap(self.ptr, self.len) };

        if let Err(error_number) = munmap_result {
            tracing::error!(kind = %error_number.kind(), "`rustix::mm::munmap returned an unhandled error.`")
        }
    }
}

/// Shared memory specific errors of [`CreateShmBufferError`](crate::shared_memory::CreateShmBufferError).
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum CreateShmRegionError {
    #[error("Failed to invoke `memfd_create`: {0}")]
    FdCreate(std::io::Error),
    #[error("Unable resize in-memory file with `ftruncate`: {0}")]
    Resize(std::io::Error),
    #[error("Failed to invoke `mmap` on in-memory file: {0}")]
    Mmap(std::io::Error),
}

impl ShmRegion {
    pub(crate) fn new(len: NonZeroUsize) -> Result<Self, CreateShmRegionError> {
        // `mmap()` will fail if len is zero.
        let len = len.get();

        // Fine to reuse name as file descriptor number is prefixed to final path.
        const MEMFD_NAME: &str = "cosplay-memfd";

        // Create an in-memory file.
        let fd = rustix::fs::memfd_create(MEMFD_NAME, rustix::fs::MemfdFlags::CLOEXEC)
            .map_err(into_io_error)
            .map_err(CreateShmRegionError::FdCreate)?;

        // Size it to the appropriate buffer size.
        rustix::fs::ftruncate(&fd, len as u64)
            .map_err(into_io_error)
            .map_err(CreateShmRegionError::Resize)?;

        // SAFETY: Passed pointer is null and therefore guaranteed to be aligned.
        let ptr = unsafe {
            rustix::mm::mmap(
                std::ptr::null_mut(),
                len,
                ProtFlags::WRITE | ProtFlags::READ,
                MapFlags::SHARED,
                &fd,
                0,
            )
        }
        .map_err(into_io_error)
        .map_err(CreateShmRegionError::Mmap)?;

        // Needed for safety assumptions further down.
        assert!(
            !ptr.is_null(),
            "`rustix::mm::mmap` returned nullptr even when the function succeeded."
        );

        let inner_ptr = ShmPointer { ptr, len };

        Ok(Self { wide_ptr: inner_ptr, fd: Arc::new(fd) })
    }

    pub(crate) fn len(&self) -> usize {
        self.wide_ptr.len
    }

    pub(crate) fn clone_fd(&self) -> Arc<OwnedFd> {
        self.fd.clone()
    }
}

/// # Safety
///
/// Caller must unsure that the server will not concurrently read or write from the memory
/// region.
impl ShmRegion {
    /// # Panics
    ///
    /// Panics if `src.len()` > `self.len()`.
    ///
    /// # Safety
    ///
    /// See safety section of implementation block.
    pub(crate) unsafe fn write(&mut self, src: &[u8]) {
        let src_ptr = src.as_ptr();

        assert!(src.len() <= self.len());

        // SAFETY:
        // - `src_ptr` is valid for reads of size `src.len()`.
        // - `self.ptr` is assumed to be valid for writes, namely:
        //   - Aligned as returned by mmap.
        //   - Not null as asserted in Self::new().
        //   - Contained within one continuous allocation.
        //   - `self.len() <= src.len()`
        //   - Caller ensures that the backing memory region is not being accessed concurrently.
        unsafe { std::ptr::copy_nonoverlapping(src_ptr, self.wide_ptr.ptr.cast(), src.len()) };
    }

    pub(crate) unsafe fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: Same variants as those held for `Self::write`.
        unsafe { std::slice::from_raw_parts_mut(self.wide_ptr.ptr.cast(), self.wide_ptr.len) }
    }

    /// # Safety
    ///
    /// See safety section of implementation block.
    pub(super) unsafe fn resize(&mut self, new_len: NonZeroUsize) -> std::io::Result<()> {
        // `mmap()` will fail if new_len is zero, and this allows
        // the API to be consistent with `Self::new`.
        let new_len = new_len.get();

        // "This [wl_shm_pool::resize] request only changes the amount of
        // bytes that are mmapped by the server and does not touch the file
        // corresponding to the file descriptor passed at creation time. It is
        // the client's responsibility to ensure that the file is at least as
        // big as the new pool size."
        if new_len > self.wide_ptr.len {
            rustix::fs::ftruncate(self.fd.as_ref(), new_len as u64).map_err(into_io_error)?;
        }

        // SAFETY: Self taken by exclusive access. Internal pointer may be moved.
        let new_ptr = unsafe { rustix::mm::mremap(self.wide_ptr.ptr, self.wide_ptr.len, new_len, MremapFlags::MAYMOVE) }?;

        // Needed for future safety assumptions.
        assert!(
            !new_ptr.is_null(),
            "`rustix::mm::mremap` returned nullptr even when the function succeeded."
        );

        self.wide_ptr.ptr = new_ptr;
        self.wide_ptr.len = new_len;

        Ok(())
    }
}

fn into_io_error(errno: rustix::io::Errno) -> std::io::Error {
    std::io::Error::from_raw_os_error(errno.raw_os_error())
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use rustix::mm::MsyncFlags;

    use super::*;

    #[test]
    fn create_sets_size() {
        let len = NonZeroUsize::new(1234).unwrap();

        let region = ShmRegion::new(len).unwrap();

        assert_size(region.fd, len.get());
    }

    #[test]
    fn create_multiple() {
        let len = NonZeroUsize::new(10).unwrap();

        // Mostly to assert that file names don't clash.
        let _pair_0 = ShmRegion::new(len).unwrap();
        let _pair_1 = ShmRegion::new(len).unwrap();
    }

    #[test]
    fn write_read() {
        let msg = b"hello shared memory!";

        let len = NonZeroUsize::new(msg.len()).unwrap();

        let mut region = ShmRegion::new(len).unwrap();

        unsafe { region.write(msg) }

        let mut recv_buffer = Vec::with_capacity(msg.len());

        let fd = Arc::into_inner(region.fd).expect("fd was cloned.");

        std::fs::File::from(fd).read_to_end(&mut recv_buffer).unwrap();

        assert_eq!(msg, recv_buffer.as_slice());
    }

    #[test]
    #[should_panic]
    fn write_overflow() {
        let len = NonZeroUsize::new(1).unwrap();

        let mut region = ShmRegion::new(len).unwrap();

        unsafe { region.write(&[0, 0]) }
    }

    #[test]
    fn unmap_on_drop() {
        let len = NonZeroUsize::new(1).unwrap();

        let region = ShmRegion::new(len).unwrap();

        let ptr = region.wide_ptr.ptr;
        let len = region.wide_ptr.len;

        // SAFETY: ptr and length are valid.
        let msync = || unsafe { rustix::mm::msync(ptr, len, MsyncFlags::empty()) };

        assert!(msync().is_ok());

        drop(region);

        // HACK: Give first msync some time to take effect.
        std::thread::sleep(std::time::Duration::from_millis(50));

        assert!(msync().is_err());
    }

    #[test]
    fn resize() {
        let old_len = NonZeroUsize::new(1234).unwrap();
        let new_len = NonZeroUsize::new(4567).unwrap();

        let mut region = ShmRegion::new(old_len).unwrap();

        assert_eq!(region.wide_ptr.len, old_len.get());

        unsafe { region.resize(new_len) }.unwrap();

        // File size has changed
        assert_size(region.fd, new_len.get());

        // Pointer size has changed
        // IMPROVEMENT: How to test that memmap is invoced?
        assert_eq!(region.wide_ptr.len, new_len.get());
    }

    fn assert_size(fd: Arc<OwnedFd>, expected: usize) -> OwnedFd {
        let fd = Arc::into_inner(fd).expect("Shared fd was cloned.");

        let file = std::fs::File::from(fd);
        let file_size = file.metadata().unwrap().len();

        assert_eq!(expected, file_size as usize);

        file.into()
    }
}
