use std::ops::{Add, Sub};

pub type Zero = u8;

pub trait SpanWidth: Copy {
    fn get_average_width(width: Self, ratio: f32) -> Self;
    fn as_f32(self) -> f32;
    fn from_f32(value: f32) -> Self;
}

impl SpanWidth for f32 {
    fn get_average_width(width: Self, ratio: f32) -> Self {
        width / ratio
    }

    fn as_f32(self) -> f32 {
        self
    }

    fn from_f32(value: f32) -> Self {
        value
    }
}

impl SpanWidth for usize {
    fn get_average_width(width: Self, ratio: f32) -> Self {
        (width as f32 / ratio).ceil() as usize
    }

    fn as_f32(self) -> f32 {
        self as f32
    }

    fn from_f32(value: f32) -> Self {
        value.ceil() as usize
    }
}

impl SpanWidth for Zero {
    fn get_average_width(_width: Self, _ratio: f32) -> Self {
        u8::MIN
    }

    fn as_f32(self) -> f32 {
        0.0
    }

    fn from_f32(_value: f32) -> Self {
        u8::MIN
    }
}

pub trait StringMetric {
    type Output: Default
        + PartialEq
        + PartialOrd
        + Copy
        + SpanWidth
        + Add<Output = Self::Output>
        + Sub<Output = Self::Output>
        + std::fmt::Debug;

    fn measure_string(&self, s: &str) -> Self::Output;

    fn measure_layout(&self, s: &str, _suffix: Option<char>) -> Self::Output {
        self.measure_string(s)
    }

    fn post_process() -> bool {
        false
    }
}

pub struct DummyMeasurer {}

impl StringMetric for DummyMeasurer {
    type Output = Zero;

    fn measure_string(&self, _s: &str) -> Self::Output {
        u8::MIN
    }
}
