use std::ops::Sub;

pub type Zero = u8;

pub trait SpanWidth: Copy {
    fn get_average_width(width: Self, ratio: f32) -> Self;
}

impl SpanWidth for f32 {
    fn get_average_width(width: Self, ratio: f32) -> Self {
        width / ratio
    }
}

impl SpanWidth for usize {
    fn get_average_width(width: Self, ratio: f32) -> Self {
        (width as f32 / ratio).ceil() as usize
    }
}

impl SpanWidth for Zero {
    fn get_average_width(_width: Self, _ratio: f32) -> Self {
        u8::MIN
    }
}

pub trait StringMetric {
    type Output: Default
        + PartialEq
        + PartialOrd
        + Copy
        + SpanWidth
        + Sub<Output = Self::Output>
        + std::fmt::Debug;

    fn measure_string(&self, s: &str) -> Self::Output;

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
