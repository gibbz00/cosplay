use cosplay_client_core::{ObjectEventsError, ObjectHandle, ScopedObjectHandle};
use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::{TrancheFlag, ZwpLinuxDmabufFeedbackV1, ZwpLinuxDmabufFeedbackV1Event};

use crate::*;

#[allow(non_camel_case_types)]
type dev_t = u64;
const DEV_T_SIZE: usize = std::mem::size_of::<dev_t>();

/// Wrapper for [`ZwpLinuxDmabufFeedbackV1`].
///
/// Feedback frames are received using [`Self::get_all`]
pub struct LinuxDmaBufFeedback {
    handle: ScopedObjectHandle<ZwpLinuxDmabufFeedbackV1>,
    // Held outside of feedback_buffer, which is reset for each frame;
    //
    // "Unless the format table contents change later, the compositor is free
    // not to send another format_table event for the same dmabuf parameters
    // feedback object."
    format_table: Option<FormatTable>,
    feedback_buffer: FeedbackBuffer,
}

#[derive(Default)]
struct FeedbackBuffer {
    main_device: Option<dev_t>,
    finished_tranches: Vec<TrancheFrame>,
    current_tranche: Option<TrancheBuffer>,
}

struct TrancheBuffer {
    device: dev_t,
    flag: Option<TrancheFlag>,
    // Need to distinguish between none and empty since format event may send an
    // empty array, yet the event must still be received.
    format: Option<TrancheFormats>,
}

/// Returned from [`LinuxDmaBufFeedback::get_all`].
#[derive(Debug, PartialEq)]
pub struct FeedbackFrame {
    // `get_all()` has checked that it points to a valid tranche.
    main_device_index: Option<usize>,
    tranches: Vec<TrancheFrame>,
}

impl FeedbackFrame {
    /// See [`MainDevice`].
    ///
    /// [`MainDevice`]: cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::MainDevice
    pub fn main_device(&self) -> Option<&TrancheFrame> {
        self.main_device_index.map(|index| &self.tranches[index])
    }

    /// In descending order of preference,
    pub fn tranches(&self) -> impl Iterator<Item = &TrancheFrame> {
        self.tranches.iter()
    }
}

/// Part of [`FeedbackFrame::tranches`].
#[derive(Debug, PartialEq)]
pub struct TrancheFrame {
    pub device: dev_t,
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
    #[error("Device array size invalid, got {0}, expected {DEV_T_SIZE}.")]
    InvalidDeviceLength(usize),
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
    #[error("Duplicate format + modifier pair found across tranches of equal device and flags. (Tranche index {0} and {1})")]
    CrossDuplicateFormat(usize, usize),
}

impl LinuxDmaBufFeedback {
    pub(crate) fn new(handle: ObjectHandle<ZwpLinuxDmabufFeedbackV1>) -> Self {
        Self {
            handle: handle.into(),
            format_table: None,
            feedback_buffer: Default::default(),
        }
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
                    let format_table = FormatTable::from_arg(format_table)?;
                    self.format_table = Some(format_table);
                }
                ZwpLinuxDmabufFeedbackV1Event::MainDevice(main_device) => {
                    // "There is exactly one main device."
                    if self.feedback_buffer.main_device.is_some() {
                        return Err(FeedbackFrameError::DuplicateMainDevice);
                    }

                    let device = parse_dev_t(main_device.device)?;

                    self.feedback_buffer.main_device = Some(device);
                }
                ZwpLinuxDmabufFeedbackV1Event::TrancheTargetDevice(target) => {
                    // "There is exactly one target device per tranche."
                    if self.feedback_buffer.current_tranche.is_some() {
                        return Err(FeedbackFrameError::TrancheNotDoneForStart);
                    }

                    let device = parse_dev_t(target.device)?;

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
                    let format_table = self.format_table.as_mut().ok_or(FeedbackFrameError::MissingFormatTable)?;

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

                    let FeedbackBuffer { finished_tranches, current_tranche, main_device } = buffer;

                    if current_tranche.is_some() {
                        return Err(FeedbackFrameError::TrancheNotDoneForFeedback);
                    }

                    // PERF: Really worth making a O(m^2 * n) check here?.
                    assert_no_duplicates(&finished_tranches)?;

                    // "The compositor must send at least one preference tranche with
                    // tranche_target_device equal to main_device."
                    let main_device_index = main_device
                        .map(|device| {
                            finished_tranches
                                .iter()
                                .enumerate()
                                .find_map(|(index, tranche)| (tranche.device == device).then_some(index))
                                .ok_or(FeedbackFrameError::MissingMainDeviceTranche)
                        })
                        .transpose()?;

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

                    return Ok(FeedbackFrame { main_device_index, tranches: finished_tranches });
                }
            }
        }
    }
}

// "Compositors must not send duplicate format+modifier pairs across two
// different tranches with the same target device and flags."
fn assert_no_duplicates(tranches: &[TrancheFrame]) -> Result<(), FeedbackFrameError> {
    // Overkill to pull itertools just for one usage of `cartesian_product()`.
    for (a_index, a_tranche) in tranches.iter().enumerate() {
        for (b_index, b_tranche) in tranches.iter().enumerate() {
            if a_index == b_index {
                continue;
            }

            if a_tranche.flag == b_tranche.flag && a_tranche.device == b_tranche.device {
                for a_pair in &a_tranche.format {
                    if b_tranche.format.contains(a_pair) {
                        return Err(FeedbackFrameError::CrossDuplicateFormat(a_index, b_index));
                    }
                }
            }
        }
    }

    Ok(())
}

fn parse_dev_t(bytes: Vec<u8>) -> Result<dev_t, FeedbackFrameError> {
    bytes
        .try_into()
        .map(dev_t::from_ne_bytes)
        .map_err(|vec| FeedbackFrameError::InvalidDeviceLength(vec.len()))
}

#[cfg(test)]
mod tests {
    use std::{assert_matches, collections::HashSet, time::Duration};

    use cosplay_client_core::TestDriver;
    use cosplay_codec::{EncodeMessage, Interface, Message};
    use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_feedback_v1::{self, MainDevice, TrancheDone, TrancheFlags, TrancheTargetDevice};

    use super::*;

    fn mock_device() -> TrancheTargetDevice {
        TrancheTargetDevice { device: 1u64.to_ne_bytes().to_vec() }
    }

    fn mock_device_other() -> TrancheTargetDevice {
        TrancheTargetDevice { device: 2u64.to_ne_bytes().to_vec() }
    }

    fn mock_flags() -> TrancheFlags {
        TrancheFlags { flags: TrancheFlag::SAMPLING.into() }
    }

    fn mock_flags_other() -> TrancheFlags {
        TrancheFlags { flags: TrancheFlag::SCANOUT.into() }
    }

    fn mock_format_table() -> zwp_linux_dmabuf_feedback_v1::FormatTable {
        format_table::test_utils::create_format_table([(1, 1)])
    }

    fn mock_format_indices() -> zwp_linux_dmabuf_feedback_v1::TrancheFormats {
        format_table::test_utils::create_formats_indices([0])
    }

    struct FeedbackDriver {
        inner: TestDriver,
        handle: LinuxDmaBufFeedback,
    }

    impl FeedbackDriver {
        fn new() -> Self {
            Self::new_with_version(ZwpLinuxDmabufFeedbackV1::VERSION)
        }

        fn new_with_version(version: u32) -> Self {
            let mut driver = TestDriver::new();

            let raw_handle = driver.bind_raw_with_version::<zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1>(version);

            let handle = LinuxDmaBufFeedback::new(raw_handle);

            Self { inner: driver, handle }
        }

        fn send<M: Message<Interface = ZwpLinuxDmabufFeedbackV1> + EncodeMessage>(&self, message: M) {
            let id = self.handle.handle.id();
            self.inner.send_event(id, message);
        }
    }

    #[tokio::test]
    async fn get_tranche_singular() {
        let mut driver = FeedbackDriver::new();

        driver.send(format_table::test_utils::create_format_table([(1, 1), (2, 2)]));
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([1]));
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let frame = driver.handle.get_all().await.unwrap();

        let expected = FeedbackFrame {
            main_device_index: None,
            tranches: vec![TrancheFrame {
                device: 1,
                flag: TrancheFlag::SAMPLING,
                format: HashSet::from_iter([(2, 2)]),
            }],
        };

        assert_eq!(expected, frame);
    }

    #[tokio::test]
    async fn get_tranche_multiple() {
        let mut driver = FeedbackDriver::new();

        driver.send(format_table::test_utils::create_format_table([(1, 1), (2, 2)]));

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([0]));
        driver.send(TrancheDone);

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([1]));
        driver.send(TrancheDone);

        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let frame = driver.handle.get_all().await.unwrap();

        let expected = FeedbackFrame {
            main_device_index: None,
            tranches: vec![
                TrancheFrame {
                    device: 1,
                    flag: TrancheFlag::SAMPLING,
                    format: HashSet::from_iter([(1, 1)]),
                },
                TrancheFrame {
                    device: 1,
                    flag: TrancheFlag::SAMPLING,
                    format: HashSet::from_iter([(2, 2)]),
                },
            ],
        };

        assert_eq!(expected, frame);
    }

    #[tokio::test]
    async fn reuse_handle() {
        let mut driver = FeedbackDriver::new();

        driver.send(format_table::test_utils::create_format_table([(2, 2), (3, 3)]));
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        driver.handle.get_all().await.unwrap();

        // Note how format table need not be sent again.
        driver.send(mock_device_other());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([1]));
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let frame = driver.handle.get_all().await.unwrap();

        let expected = FeedbackFrame {
            main_device_index: None,
            tranches: vec![TrancheFrame {
                device: 2,
                flag: TrancheFlag::SAMPLING,
                format: HashSet::from_iter([(3, 3)]),
            }],
        };

        assert_eq!(expected, frame);
    }

    #[tokio::test]
    async fn multiple_formats_are_appended() {
        let mut driver = FeedbackDriver::new();

        driver.send(format_table::test_utils::create_format_table([(1, 1), (2, 2)]));

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([0]));
        driver.send(format_table::test_utils::create_formats_indices([1]));
        driver.send(TrancheDone);

        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let frame = driver.handle.get_all().await.unwrap();

        let expected = FeedbackFrame {
            main_device_index: None,
            tranches: vec![TrancheFrame {
                device: 1,
                flag: TrancheFlag::SAMPLING,
                format: HashSet::from_iter([(1, 1), (2, 2)]),
            }],
        };

        assert_eq!(expected, frame);
    }

    #[tokio::test]
    async fn format_append_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(mock_format_indices());

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(
            error,
            FeedbackFrameError::TrancheFormatAppend(TrancheFormatsAppendError::DuplicatePair(_, _))
        );
    }

    #[tokio::test]
    async fn cancel_safety() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());

        let timeout = tokio::time::timeout(Duration::from_millis(10), driver.handle.get_all()).await;
        assert!(timeout.is_err());

        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let frame = driver.handle.get_all().await.unwrap();

        let expected = FeedbackFrame {
            main_device_index: None,
            tranches: vec![TrancheFrame {
                device: 1,
                flag: TrancheFlag::SAMPLING,
                format: HashSet::from_iter([(1, 1)]),
            }],
        };

        assert_eq!(expected, frame);
    }

    #[tokio::test]
    async fn empty_flags_after_version_five_error() {
        let mut driver = FeedbackDriver::new_with_version(6);

        seed_empty(&mut driver);

        let error = driver.handle.get_all().await.unwrap_err();
        assert_matches!(error, FeedbackFrameError::EmptyTrancheFlags);
    }

    #[tokio::test]
    async fn empty_flags_before_version_six_ok() {
        let mut driver = FeedbackDriver::new_with_version(5);

        seed_empty(&mut driver);

        let result = driver.handle.get_all().await;
        assert!(result.is_ok());
    }

    fn seed_empty(driver: &mut FeedbackDriver) {
        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);
    }

    #[tokio::test]
    async fn no_sampling_tranch_after_version_five_error() {
        let mut driver = FeedbackDriver::new_with_version(6);

        seed_no_sampling(&mut driver);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::NoSamplingTranche);
    }

    #[tokio::test]
    async fn no_sampling_tranch_before_version_six_ok() {
        let mut driver = FeedbackDriver::new_with_version(5);

        seed_no_sampling(&mut driver);

        let result = driver.handle.get_all().await;

        assert!(result.is_ok());
    }

    fn seed_no_sampling(driver: &mut FeedbackDriver) {
        driver.send(format_table::test_utils::create_format_table([(1, 1)]));
        driver.send(mock_device());
        driver.send(TrancheFlags { flags: TrancheFlag::SCANOUT.into() });
        driver.send(format_table::test_utils::create_formats_indices([0]));
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);
    }

    #[tokio::test]
    async fn tranche_event_without_start_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(format_table::test_utils::create_format_table([(1, 1)]));
        driver.send(mock_flags());

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::NoTrancheStart);
    }

    #[tokio::test]
    async fn missing_format_table_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(format_table::test_utils::create_formats_indices([0]));

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::MissingFormatTable);
    }

    #[tokio::test]
    async fn missing_tranche_format_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(TrancheDone);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::MissingTrancheFormat);
    }

    #[tokio::test]
    async fn tranche_done_twice_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);
        driver.send(TrancheDone);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::NoTrancheStart);
    }

    #[tokio::test]
    async fn duplicate_tranche_flags_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_flags());

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::DuplicateTrancheFlags);
    }

    #[tokio::test]
    async fn get_tranche_with_main_device() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(MainDevice { device: mock_device().device });
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);
        let feedback = driver.handle.get_all().await.unwrap();

        let index = feedback.main_device_index.unwrap();
        assert_eq!(0, index);

        let main_device = feedback.main_device().unwrap();
        assert_eq!(&feedback.tranches[index], main_device)
    }

    #[tokio::test]
    async fn duplicate_main_device_error() {
        let mut driver = FeedbackDriver::new();

        let main_device = MainDevice { device: mock_device().device };

        driver.send(mock_format_table());
        driver.send(main_device.clone());
        driver.send(main_device);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::DuplicateMainDevice);
    }

    #[tokio::test]
    async fn missing_main_device_tranche_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(MainDevice { device: mock_device().device });
        driver.send(mock_device_other());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::MissingMainDeviceTranche);
    }

    #[tokio::test]
    async fn target_device_before_prior_tranch_done_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_device());

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::TrancheNotDoneForStart);
    }

    #[tokio::test]
    async fn feedback_done_before_tranch_done_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());
        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::TrancheNotDoneForFeedback);
    }

    #[tokio::test]
    async fn cross_tranche_not_duplicate_device_ok() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(mock_device_other());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let result = driver.handle.get_all().await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn cross_tranche_not_duplicate_flags_ok() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(mock_device());
        driver.send(mock_flags_other());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let result = driver.handle.get_all().await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn cross_tranche_duplicate_pair_error() {
        let mut driver = FeedbackDriver::new();

        driver.send(mock_format_table());

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(mock_device());
        driver.send(mock_flags());
        driver.send(mock_format_indices());
        driver.send(TrancheDone);

        driver.send(zwp_linux_dmabuf_feedback_v1::Done);

        let error = driver.handle.get_all().await.unwrap_err();

        assert_matches!(error, FeedbackFrameError::CrossDuplicateFormat(0, 1));
    }

    #[test]
    fn cross_tranche_duplicate() {
        assert!(is_duplicate([(0, 0)], [(0, 0)]));
        assert!(is_duplicate([(0, 0), (1, 1)], [(1, 1)]));
        assert!(is_duplicate([(1, 1)], [(0, 0), (1, 1)]));

        // different format
        assert!(!is_duplicate([(1, 0)], [(0, 0)]));
        assert!(!is_duplicate([(0, 0)], [(1, 0)]));

        // different modifier
        assert!(!is_duplicate([(0, 1)], [(0, 0)]));
        assert!(!is_duplicate([(0, 0)], [(0, 1)]));

        fn is_duplicate(a: impl IntoIterator<Item = (u32, u64)>, b: impl IntoIterator<Item = (u32, u64)>) -> bool {
            let tranches = &[
                TrancheFrame { device: 1, flag: TrancheFlag::empty(), format: HashSet::from_iter(a) },
                TrancheFrame { device: 1, flag: TrancheFlag::empty(), format: HashSet::from_iter(b) },
            ];

            assert_no_duplicates(tranches).is_err()
        }
    }
}
