use std::collections::HashSet;

use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::{self};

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

/// Returned from a failure in creating a [`FormatTable`].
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

            let cell = self
                .get(index)
                .ok_or(TrancheFormatsAppendError::IndexOutOfBounds(index, self.ptr.len()))?;

            let format = cell.format;
            let modifier = cell.modifier;

            // "Compositors must not send duplicate format + modifier
            // pairs within the same tranche..."
            if !set.insert((format, modifier)) {
                return Err(TrancheFormatsAppendError::DuplicatePair(format, modifier));
            }
        }

        Ok(())
    }

    fn get(&self, index: u16) -> Option<&Cell> {
        // SAFETY: Pointer is:
        // * Not null.
        // * Aligned.
        // * Not concurrently accessed by compositor: "Compositors are not allowed to mutate the
        //   table file contents once this [format_table] event has been sent."
        unsafe { &*self.ptr }.get(index as usize)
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
mod tests {
    use super::*;

    #[test]
    fn cell_size() {
        assert_eq!(16, std::mem::size_of::<Cell>())
    }

    // --- Table

    #[test]
    fn zero_length_error() {
        todo!()
    }

    #[test]
    fn invalid_length_error() {
        // not divisible by sixteen
        todo!()
    }

    #[test]
    fn unmap_on_drop() {
        todo!()
    }

    #[test]
    fn get_out_of_bounds_error() {
        todo!()
    }

    #[test]
    fn get_ok() {
        todo!()
    }

    // --- Set

    #[test]
    fn indices_array_len_error() {
        todo!()
    }

    #[test]
    fn build_format_map() {
        // Ok case of combining format table and a index array.
    }

    #[test]
    fn duplicate_pair_error() {
        // (1, 2) and (1, 1) or (2, 1) (2, 3) is ok,
        // but not (1,1) and (1,1)
    }
}
