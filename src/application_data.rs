use crate::buffer::CryptoBuffer;
use crate::record::RecordHeader;
use core::fmt::{Debug, Formatter};

pub struct ApplicationData<'a> {
    pub(crate) header: RecordHeader,
    pub(crate) data: CryptoBuffer<'a>,
}

impl Debug for ApplicationData<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "defmt")]
impl<'a> defmt::Format for ApplicationData<'a> {
    fn format(&self, f: defmt::Formatter<'_>) { panic!("STUB: not implemented") }
}

impl<'a> ApplicationData<'a> {
    pub fn new(rx_buf: CryptoBuffer<'a>, header: RecordHeader) -> ApplicationData<'a> { panic!("STUB: not implemented") }
}
