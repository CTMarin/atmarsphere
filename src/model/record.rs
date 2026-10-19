use crate::model::{ObservationTime, PressureReading};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Record {
    pub time: ObservationTime,
    pub pressure: PressureReading,
}
