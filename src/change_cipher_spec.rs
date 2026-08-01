use crate::TlsError;
use crate::buffer::CryptoBuffer;
use crate::parse_buffer::ParseBuffer;

#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ChangeCipherSpec {}

#[allow(clippy::unnecessary_wraps)] 
impl ChangeCipherSpec {
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn read(_rx_buf: &mut [u8]) -> Result<Self, TlsError> { panic!("STUB: not implemented") }

    #[allow(dead_code)]
    pub fn parse(_: &mut ParseBuffer) -> Result<Self, TlsError> { panic!("STUB: not implemented") }

    #[allow(dead_code, clippy::unused_self)]
    pub(crate) fn encode(self, buf: &mut CryptoBuffer<'_>) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

impl Default for ChangeCipherSpec {
    fn default() -> Self { panic!("STUB: not implemented") }
}
