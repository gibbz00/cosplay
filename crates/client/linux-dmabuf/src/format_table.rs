use std::collections::HashSet;

use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::{self};

#[derive(Debug)]
pub(crate) struct FormatTable {
    ptr: *mut [Cell],
    original_len: usize,
}

/// (Format, Modifier)
pub type TrancheFormats = HashSet<(u32, u64)>;

#[repr(C)]
struct Cell {
    format: u32,
    _padding: u32,
    modifier: u64,
}

/// Returned from a failure in creating a format table from the corresponding feedback event.
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum FormatTableError {
    // `mmap()` will fail if len is zero.
    #[error("Received format table length of zero bytes.")]
    ZeroLength,
    #[error("Invalid format table length provided: '{0}'. Length must be divisible by 16.")]
    InvalidLength(usize),
    #[error("Failed to invoke `mmap` on format table.")]
    Mmap(std::io::Error),
}

/// Returned from an error in appending formats to [`TrancheFormats`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum TrancheFormatsAppendError {
    #[error("`tranche_formats` event returned an array of invalid length: '{0}'. Length must be divisible by 2. ")]
    InvalidArrayLength(usize),
    #[error("Format index '{0}' out of bounds for a table with {1} elements.")]
    IndexOutOfBounds(u16, usize),
    #[error("Received a duplicate format ('{0}') modifier ('{1}') pair within a tranche.")]
    DuplicatePair(u32, u64),
}

impl FormatTable {
    pub(crate) fn from_arg(arg: zwp_linux_dmabuf_feedback_v1::FormatTable) -> Result<Self, FormatTableError> {
        let len = arg.size as usize;

        if len == 0 {
            return Err(FormatTableError::ZeroLength);
        }

        if !len.is_multiple_of(std::mem::size_of::<Cell>()) {
            return Err(FormatTableError::InvalidLength(len));
        }

        // SAFETY: Passed pointer is null and therefore guaranteed to be aligned.
        let ptr = unsafe {
            // "The client must map the file descriptor in read-only private mode."
            rustix::mm::mmap(
                std::ptr::null_mut(),
                len,
                rustix::mm::ProtFlags::READ,
                rustix::mm::MapFlags::PRIVATE,
                &arg.fd,
                0,
            )
        }
        .map_err(into_io_error)
        .map_err(FormatTableError::Mmap)?;

        // Needed for safety assumptions in `get()`.
        assert!(
            !ptr.is_null(),
            "`rustix::mm::mremap` returned nullptr even when the function succeeded."
        );

        // `Self` drop calls munmap.
        drop(arg.fd);

        let ptr = ptr.cast::<Cell>().cast_slice(len / std::mem::size_of::<Cell>());

        Ok(Self { ptr, original_len: len })
    }

    pub(crate) fn append_set(
        &self,
        arg: &zwp_linux_dmabuf_feedback_v1::TrancheFormats,
        set: &mut TrancheFormats,
    ) -> Result<(), TrancheFormatsAppendError> {
        let (chunks, remainder) = arg.indices.as_chunks::<{ std::mem::size_of::<u16>() }>();

        if !remainder.is_empty() {
            return Err(TrancheFormatsAppendError::InvalidArrayLength(arg.indices.len()));
        }

        for chunk in chunks {
            let index = u16::from_ne_bytes(*chunk);

            let (format, modifier) = self
                .get(index)
                .ok_or(TrancheFormatsAppendError::IndexOutOfBounds(index, self.ptr.len()))?;

            // "Compositors must not send duplicate format + modifier
            // pairs within the same tranche..."
            if !set.insert((format, modifier)) {
                return Err(TrancheFormatsAppendError::DuplicatePair(format, modifier));
            }
        }

        Ok(())
    }

    fn get(&self, index: u16) -> Option<(u32, u64)> {
        // SAFETY: Pointer is:
        // * Not null.
        // * Aligned.
        // * Not concurrently accessed by compositor: "Compositors are not allowed to mutate the
        //   table file contents once this [format_table] event has been sent."
        unsafe { &*self.ptr }.get(index as usize).map(|cell| (cell.format, cell.modifier))
    }
}

fn into_io_error(errno: rustix::io::Errno) -> std::io::Error {
    std::io::Error::from_raw_os_error(errno.raw_os_error())
}

impl Drop for FormatTable {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` is:
        // * Aligned.
        // * Exclusively owned.
        // * Has a page size of `self.original_len`.
        let munmap_result = unsafe { rustix::mm::munmap(self.ptr.cast(), self.original_len) };

        if let Err(error_number) = munmap_result {
            tracing::error!(kind = %error_number.kind(), "`rustix::mm::munmap` returned an unhandled error.")
        }
    }
}

#[cfg(test)]
pub(crate) mod test_utils {
    use std::{os::fd::OwnedFd, sync::Arc};

    use rustix::mm::{MapFlags, ProtFlags};
    use zwp_linux_dmabuf_feedback_v1::{FormatTable as ProtocolFormatTable, TrancheFormats as ProtocolTrancheFormats};

    use super::*;

    pub(super) fn create_memfd() -> OwnedFd {
        const FD_NAME: &str = "cosplay-linux-dmabuf-tests";
        rustix::fs::memfd_create(FD_NAME, rustix::fs::MemfdFlags::CLOEXEC).unwrap()
    }

    pub(crate) fn create_formats_indices(indices: impl IntoIterator<Item = u16>) -> ProtocolTrancheFormats {
        let indices = indices.into_iter().flat_map(|index| index.to_ne_bytes()).collect();
        zwp_linux_dmabuf_feedback_v1::TrancheFormats { indices }
    }

    pub(crate) fn create_format_table(pairs: impl IntoIterator<Item = (u32, u64)>) -> ProtocolFormatTable {
        let fd = create_memfd();

        let cells = pairs
            .into_iter()
            .map(|(format, modifier)| Cell { format, _padding: 0, modifier })
            .collect::<Vec<_>>();

        let byte_count = cells.len() * std::mem::size_of::<Cell>();

        rustix::fs::ftruncate(&fd, byte_count as u64).unwrap();

        // SAFETY: Passed pointer is null and therefore guaranteed to be aligned.
        let mem_ptr = unsafe {
            rustix::mm::mmap(
                std::ptr::null_mut(),
                byte_count,
                ProtFlags::WRITE | ProtFlags::READ,
                MapFlags::SHARED,
                &fd,
                0,
            )
        }
        .unwrap();

        assert!(!mem_ptr.is_null());

        let cells_ptr = cells.as_slice().as_ptr();

        // SAFETY:
        // - `cells_ptr` is valid for reads of size `byte_count.
        // - `mem_ptr` is assumed to be valid for writes, namely:
        //   - Aligned as returned by mmap.
        //   - Not null as asserted.
        //   - Contained within one continuous allocation.
        //   - Shared length with cells slice.
        //   - Backing memory region and cells slice is not being accessed concurrently.
        unsafe { std::ptr::copy_nonoverlapping(cells_ptr, mem_ptr.cast(), byte_count) };

        // SAFETY: `mem_ptr` is aligned, exclusively owned, and has a page size of `byte_count`.
        unsafe { rustix::mm::munmap(mem_ptr, byte_count) }.unwrap();

        ProtocolFormatTable { fd: Arc::new(fd), size: byte_count as u32 }
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_matches, sync::Arc};

    use zwp_linux_dmabuf_feedback_v1::{FormatTable as ProtocolFormatTable, TrancheFormats as ProtocolTrancheFormats};

    use super::{test_utils::*, *};

    fn prepare_table(pairs: impl IntoIterator<Item = (u32, u64)>) -> FormatTable {
        let arg = create_format_table(pairs);
        FormatTable::from_arg(arg).unwrap()
    }

    #[test]
    fn cell_size() {
        assert_eq!(16, std::mem::size_of::<Cell>())
    }

    #[test]
    fn zero_length_error() {
        let err = FormatTable::from_arg(ProtocolFormatTable { fd: Arc::new(create_memfd()), size: 0 }).unwrap_err();
        assert_matches!(err, FormatTableError::ZeroLength);
    }

    #[test]
    fn invalid_length_error() {
        let fd = Arc::new(create_memfd());

        let err = FormatTable::from_arg(ProtocolFormatTable { fd: fd.clone(), size: 15 }).unwrap_err();
        assert_matches!(err, FormatTableError::InvalidLength(15));

        let err = FormatTable::from_arg(ProtocolFormatTable { fd, size: 31 }).unwrap_err();
        assert_matches!(err, FormatTableError::InvalidLength(31));
    }

    #[test]
    fn get_ok() {
        let table = prepare_table([(1, 0), (0, 2), (1, 3)]);

        assert_eq!((1, 0), table.get(0).unwrap());
        assert_ne!((0, 1), table.get(1).unwrap());
        assert_eq!((1, 3), table.get(2).unwrap());
    }

    #[test]
    fn get_out_of_bounds_none() {
        let table = prepare_table([(1, 0), (0, 0), (1, 3)]);

        assert!(table.get(0).is_some());
        assert!(table.get(2).is_some());
        assert!(table.get(3).is_none());
    }

    #[test]
    fn unmap_on_drop() {
        let table = prepare_table([(1, 1)]);

        let ptr = table.ptr;
        let len = table.original_len;

        let msync = ||
        // SAFETY: ptr and len are valid.
        unsafe { rustix::mm::msync(ptr.cast(), len, rustix::mm::MsyncFlags::empty()) };

        assert!(msync().is_ok());

        drop(table);

        // HACK: Give first msync some time to take effect.
        std::thread::sleep(std::time::Duration::from_millis(100));

        assert!(msync().is_err());
    }

    #[test]
    fn indices_array_len_error() {
        let table = prepare_table([(1, 0)]);

        let mut set = HashSet::new();

        let arg = ProtocolTrancheFormats { indices: vec![1, 2, 2] };
        assert!(!arg.indices.len().is_multiple_of(2));

        let error = table.append_set(&arg, &mut set).unwrap_err();

        assert_matches!(error, TrancheFormatsAppendError::InvalidArrayLength(3))
    }

    #[test]
    fn index_out_of_bounds_error() {
        let table = prepare_table([(1, 0)]);

        let mut set = HashSet::new();

        let arg = create_formats_indices([1]);

        let error = table.append_set(&arg, &mut set).unwrap_err();

        assert_matches!(error, TrancheFormatsAppendError::IndexOutOfBounds(1, 1))
    }

    #[test]
    fn append_set() {
        let table = prepare_table([(1, 1), (2, 2), (3, 3)]);
        let arg = create_formats_indices([2, 0]);
        let mut set = HashSet::new();

        assert!(set.is_empty());

        table.append_set(&arg, &mut set).unwrap();

        assert_eq!(2, set.len());
        assert!(set.contains(&(1, 1)));
        assert!(set.contains(&(3, 3)));
    }

    #[test]
    fn duplicate_pair_by_value_error() {
        // Table may contain duplicates.
        let table = prepare_table([(1, 1), (1, 1)]);

        // Separate indexes but same table value.
        let arg = create_formats_indices([0, 1]);

        let mut set = HashSet::new();

        let error = table.append_set(&arg, &mut set).unwrap_err();
        assert_matches!(error, TrancheFormatsAppendError::DuplicatePair(1, 1));
    }

    #[test]
    fn duplicate_pair_by_index_error() {
        let table = prepare_table([(1, 1)]);

        // Same index results in same table value.
        let arg = create_formats_indices([0, 0]);

        let mut set = HashSet::new();

        let error = table.append_set(&arg, &mut set).unwrap_err();
        assert_matches!(error, TrancheFormatsAppendError::DuplicatePair(1, 1));
    }

    #[test]
    fn duplicate_pair_must_match_both() {
        let table = prepare_table([(0, 1), (1, 0), (1, 1)]);

        let arg = create_formats_indices([0, 1, 2]);

        let mut set = HashSet::new();

        assert!(table.append_set(&arg, &mut set).is_ok());
    }
}
