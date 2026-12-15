use crate::core::wire::{RawDate, RawDecimal, RawNum, RawNumU64, WireField};

pub(crate) fn nonempty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

pub(crate) fn nonempty_string(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

pub(crate) trait WireRaw {
    type Raw;

    fn raw(self) -> Option<Self::Raw>;
}

impl<T> WireRaw for RawNum<T> {
    type Raw = T;

    fn raw(self) -> Option<Self::Raw> {
        self.raw
    }
}

impl WireRaw for RawDecimal {
    type Raw = paft::Decimal;

    fn raw(self) -> Option<Self::Raw> {
        self.raw
    }
}

impl WireRaw for RawDate {
    type Raw = i64;

    fn raw(self) -> Option<Self::Raw> {
        self.raw
    }
}

impl WireRaw for RawNumU64 {
    type Raw = u64;

    fn raw(self) -> Option<Self::Raw> {
        self.raw
    }
}

/// The raw number of a wire field, or `None` when it is absent or malformed.
pub(crate) fn wire_raw<T: Copy + WireRaw>(value: &impl WireField<T>) -> Option<T::Raw> {
    value.as_ref().copied().and_then(WireRaw::raw)
}
