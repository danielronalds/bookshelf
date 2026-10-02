use clap::ValueEnum;

use crate::state::Status;

/// A reading status without its event date or description.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum StatusFilter {
    Read,
    Unread,
    Started,
    Dnf,
}

impl From<&Status> for StatusFilter {
    fn from(status: &Status) -> Self {
        match status {
            Status::Read { .. } => Self::Read,
            Status::Unread { .. } => Self::Unread,
            Status::Started { .. } => Self::Started,
            Status::Dnf { .. } => Self::Dnf,
        }
    }
}
