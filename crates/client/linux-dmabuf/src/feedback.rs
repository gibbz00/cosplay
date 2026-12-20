use cosplay_client_core::{ObjectEventsError, ObjectHandle, ScopedObjectHandle};
use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::{
    TrancheFlag, TrancheTargetDevice, ZwpLinuxDmabufFeedbackV1, ZwpLinuxDmabufFeedbackV1Event,
};

use crate::*;

/// Wrapper for [`ZwpLinuxDmabufFeedbackV1`].
///
/// Feedback frames are received using [`Self::get_all`]
pub struct LinuxDmaBufFeedback {
    handle: ScopedObjectHandle<ZwpLinuxDmabufFeedbackV1>,
    feedback_buffer: FeedbackBuffer,
}

#[derive(Default)]
struct FeedbackBuffer {
    format_table: Option<FormatTable>,
    main_device: Option<TrancheTargetDevice>,
    finished_tranches: Vec<TrancheFrame>,
    current_tranche: Option<TrancheBuffer>,
}

struct TrancheBuffer {
    device: TrancheTargetDevice,
    flag: Option<TrancheFlag>,
    // Need to distinguish between none and empty since format event may send an
    // empty array, yet the event must still be received.
    format: Option<TrancheFormats>,
}

/// Returned from [`LinuxDmaBufFeedback::get_all`].
pub struct FeedbackFrame {
    /// See [`MainDevice`].
    ///
    /// [`MainDevice`]: cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::MainDevice
    pub main_device: Option<TrancheTargetDevice>,
    /// In descending order of preference,
    pub tranches: Vec<TrancheFrame>,
}

/// Part of [`FeedbackFrame::tranches`].
pub struct TrancheFrame {
    pub device: TrancheTargetDevice,
    pub flag: TrancheFlag,
    /// All formats and modifiers in the same tranche have the same preference.
    pub format: TrancheFormats,
}

/// Error returned from [`LinuxDmaBufFeedback::get_all`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum FeedbackFrameError {
    #[error("Failed to receive event.")]
    Event(#[from] ObjectEventsError),
    #[error("Failed to create format table.")]
    FormatTableCreate(#[from] FormatTableError),
    #[error("Failed extends tranche format set.")]
    TrancheFormatAppend(#[from] TrancheFormatsAppendError),
    #[error("Only one main device may be specified")]
    DuplicateMainDevice,
    #[error("Missing tranche for main device.")]
    MissingMainDeviceTranche,
    #[error("Tranche target device received before current tranche received done.")]
    TrancheNotDoneForStart,
    #[error("Received tranche event without a tranche start (tranche device) event.")]
    NoTrancheStart,
    #[error("More than one flag event received for a given tranche.")]
    DuplicateTrancheFlags,
    #[error("No tranche flags were received prior to a tranche done event.")]
    EmptyTrancheFlags,
    #[error("Feedback done received before current tranche received done.")]
    TrancheNotDoneForFeedback,
    #[error("No trache_format event received prior to tranche done.")]
    MissingTrancheFormat,
    #[error("No format table received prior to tranche format event.")]
    MissingFormatTable,
    #[error("Missing at least one tranche with the sampling flag set.")]
    NoSamplingTranche,
    #[error("Duplicate format + modifier pair found across tranches of equal device and flags. (Index {0} and {1})")]
    CrossDuplicateFormat(usize, usize),
}

impl LinuxDmaBufFeedback {
    pub(crate) fn new(handle: ObjectHandle<ZwpLinuxDmabufFeedbackV1>) -> Self {
        Self { handle: handle.into(), feedback_buffer: Default::default() }
    }

    /// Wait and validate all events required to create a complete [`FeedbackFrame`].
    ///
    /// # Cancel Safety
    ///
    /// This method cancel safe. Processed events are placed in an internal framing buffer, which is
    /// then emptied upon the final [`Done`] event.
    ///
    /// # Error Handling
    ///
    /// `zwp_linux_dmabuf_feedback_v1` describes lots of orders of operation and invariants which
    /// should be upheld. `get_all()` tries to validate all of them, returning
    /// [`FeedbackFrameError`] if anything is considered invalid.
    ///
    /// It does not, however, clear internal framing buffer upon an error. All
    /// [`FeedbackFrameError`]  should nonetheless be considered fatal. Users should as such drop
    /// the [`LinuxDmaBufFeedback`] and attempt to create a new one.
    ///
    /// [`Done`]: cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::Done
    pub async fn get_all(&mut self) -> Result<FeedbackFrame, FeedbackFrameError> {
        loop {
            match self.handle.event().recv().await? {
                ZwpLinuxDmabufFeedbackV1Event::FormatTable(format_table) => {
                    // "The compositor sends a format_table event at least once for each dmabuf
                    // parameters feedback object, before any tranche events."
                    //
                    // If I've interpreted the spec correctly:
                    //
                    // * No need to check if already set. Format table may be present if the
                    //   contents change during the of the feedback object.
                    //
                    // * No need to clear all previous tranches. Since any format table must still
                    //   be sent before tranches events.
                    let format_table = FormatTable::from_arg(format_table)?;
                    self.feedback_buffer.format_table = Some(format_table);
                }
                ZwpLinuxDmabufFeedbackV1Event::MainDevice(main_device) => {
                    // "There is exactly one main device."
                    if self.feedback_buffer.current_tranche.is_some() || !self.feedback_buffer.finished_tranches.is_empty() {
                        return Err(FeedbackFrameError::DuplicateMainDevice);
                    }

                    self.feedback_buffer.current_tranche = Some(TrancheBuffer {
                        device: TrancheTargetDevice { device: main_device.device },
                        flag: None,
                        format: Default::default(),
                    });
                }
                ZwpLinuxDmabufFeedbackV1Event::TrancheTargetDevice(device) => {
                    // "There is exactly one target device per tranche."
                    if self.feedback_buffer.current_tranche.is_some() {
                        return Err(FeedbackFrameError::TrancheNotDoneForStart);
                    }

                    self.feedback_buffer.current_tranche = Some(TrancheBuffer { device, flag: None, format: Default::default() });
                }
                ZwpLinuxDmabufFeedbackV1Event::TrancheFlags(event) => {
                    let Some(tranche_buffer) = &mut self.feedback_buffer.current_tranche else {
                        return Err(FeedbackFrameError::NoTrancheStart);
                    };

                    if tranche_buffer.flag.is_some() {
                        return Err(FeedbackFrameError::DuplicateTrancheFlags);
                    }

                    tranche_buffer.flag = Some(event.flags.inner());
                }
                ZwpLinuxDmabufFeedbackV1Event::TrancheFormats(formats) => {
                    let Some(tranche_buffer) = &mut self.feedback_buffer.current_tranche else {
                        return Err(FeedbackFrameError::NoTrancheStart);
                    };

                    // Format table event should have before any tranche events.
                    let format_table = self
                        .feedback_buffer
                        .format_table
                        .as_mut()
                        .ok_or(FeedbackFrameError::MissingFormatTable)?;

                    let set = tranche_buffer.format.get_or_insert_default();
                    format_table.append_set(&formats, set)?;
                }
                ZwpLinuxDmabufFeedbackV1Event::TrancheDone(_) => {
                    let Some(tranche_buffer) = std::mem::take(&mut self.feedback_buffer.current_tranche) else {
                        return Err(FeedbackFrameError::NoTrancheStart);
                    };

                    let device = tranche_buffer.device;

                    let Some(format) = tranche_buffer.format else {
                        return Err(FeedbackFrameError::MissingTrancheFormat);
                    };

                    // "With version 6 and above, the compositor must set at
                    // least one flag in each tranche."
                    let flag = match tranche_buffer.flag {
                        Some(flag) => flag,
                        None => match self.handle.resolved_version() >= 6 {
                            true => return Err(FeedbackFrameError::EmptyTrancheFlags),
                            false => TrancheFlag::empty(),
                        },
                    };

                    let tranche_frame = TrancheFrame { device, flag, format };

                    self.feedback_buffer.finished_tranches.push(tranche_frame);
                }
                ZwpLinuxDmabufFeedbackV1Event::Done(_) => {
                    let buffer = std::mem::take(&mut self.feedback_buffer);

                    let FeedbackBuffer { format_table, finished_tranches, current_tranche, main_device } = buffer;

                    if current_tranche.is_some() {
                        return Err(FeedbackFrameError::TrancheNotDoneForFeedback);
                    }

                    // PERF: Really worth making a O(m^2 * n) check here?.
                    assert_no_duplicates(&finished_tranches)?;

                    // Don't think there's a need to keep it around anymore.
                    drop(format_table);

                    // "The compositor must send at least one preference tranche with
                    // tranche_target_device equal to main_device."
                    if main_device
                        .as_ref()
                        .is_some_and(|device| finished_tranches.iter().find(|tranche| &tranche.device == device).is_none())
                    {
                        return Err(FeedbackFrameError::MissingMainDeviceTranche);
                    }

                    // "With version 6 and above, the compositor must always advertise at least one
                    // tranche with the sampling flag set."
                    if self.handle.resolved_version() >= 6
                        && finished_tranches
                            .iter()
                            .find(|frame| frame.flag.contains(TrancheFlag::SAMPLING))
                            .is_none()
                    {
                        return Err(FeedbackFrameError::NoSamplingTranche);
                    }

                    return Ok(FeedbackFrame { main_device, tranches: finished_tranches });
                }
            }
        }
    }
}

// "Compositors must not send duplicate format+modifier pairs across two
// different tranches with the same target device and flags."
fn assert_no_duplicates(tranches: &[TrancheFrame]) -> Result<(), FeedbackFrameError> {
    // Overkill to pull itertools just for one usage of `cartesian_product()`.
    for (a_index, a_value) in tranches.iter().enumerate() {
        for (b_index, b_value) in tranches.iter().enumerate() {
            if a_index == b_index {
                continue;
            }

            if a_value.flag == b_value.flag && a_value.device == b_value.device {
                for a_pair in &a_value.format {
                    if b_value.format.contains(a_pair) {
                        return Err(FeedbackFrameError::CrossDuplicateFormat(a_index, b_index));
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_all() {
        // non-error case
    }

    #[test]
    fn empty_flags_after_version_five_error() {
        todo!()
    }

    #[test]
    fn empty_flags_before_version_six_ok() {
        todo!()
    }

    #[test]
    fn no_sampling_tranch_after_version_five_error() {
        todo!()
    }

    #[test]
    fn no_sampling_tranch_before_version_six_ok() {
        todo!()
    }

    #[test]
    fn tranche_format_without_start_error() {
        todo!()
    }

    #[test]
    fn missing_format_table_error() {
        todo!()
    }

    #[test]
    fn multiple_tranche_format_events_ok() {
        // assert that format set is appended, not overwritten
        todo!()
    }

    #[test]
    fn tranche_flags_without_start_error() {
        todo!()
    }

    #[test]
    fn tranche_done_without_start_error() {
        // done can not be sent twice
        todo!()
    }

    #[test]
    fn duplicate_tranche_flags_error() {
        todo!()
    }

    #[test]
    fn duplicate_main_device_error() {
        todo!()
    }

    #[test]
    fn no_main_device_tranche_error() {
        todo!()
    }

    #[test]
    fn cross_tranche_duplicate_pair_error() {
        // ok is ethier device or flags do not match,
        // if they do match, then both format and modifier must match
        todo!()
    }

    #[test]
    fn target_device_before_prior_tranch_done_error() {
        // target decide may not be sent twice.
        todo!()
    }

    #[test]
    fn feedback_done_before_tranch_done_error() {
        todo!()
    }
}
