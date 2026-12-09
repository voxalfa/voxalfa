use std::ops::{Add, Sub};

pub trait StringMetric {
    type Output: Default
        + PartialEq
        + PartialOrd
        + Copy
        + Add<Output = Self::Output>
        + Sub<Output = Self::Output>
        + std::fmt::Debug;

    fn measure_string(&self, s: &str) -> Self::Output;
}

pub struct DummyMeasurer {}

impl StringMetric for DummyMeasurer {
    type Output = u8;

    fn measure_string(&self, _s: &str) -> Self::Output {
        u8::MIN
    }
}
