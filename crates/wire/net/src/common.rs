use std::{collections::VecDeque, os::fd::OwnedFd};

pub(super) fn get_descriptors_impl(inbound_fds: &mut VecDeque<OwnedFd>, count: u8) -> Option<Vec<OwnedFd>> {
    let count = count as usize;

    if inbound_fds.len() < count {
        return None;
    }

    let fds = inbound_fds.drain(..count).collect();

    Some(fds)
}
