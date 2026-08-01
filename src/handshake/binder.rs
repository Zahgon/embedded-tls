use crate::TlsError;
use crate::buffer::CryptoBuffer;
use core::fmt::{Debug, Formatter};

use generic_array::{ArrayLength, GenericArray};

pub struct PskBinder<N: ArrayLength<u8>> {
    pub verify: GenericArray<u8, N>,
}

#[cfg(feature = "defmt")]
impl<N: ArrayLength<u8>> defmt::Format for PskBinder<N> {
    fn format(&self, f: defmt::Formatter<'_>) { panic!("STUB: not implemented") }
}

impl<N: ArrayLength<u8>> Debug for PskBinder<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl<N: ArrayLength<u8>> PskBinder<N> {
    pub(crate) fn encode(&self, buf: &mut CryptoBuffer<'_>) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    #[allow(dead_code)]
    pub fn len() -> usize { panic!("STUB: not implemented") }
}
