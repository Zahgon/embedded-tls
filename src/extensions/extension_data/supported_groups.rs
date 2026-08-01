use heapless::Vec;

use crate::{
    TlsError,
    buffer::CryptoBuffer,
    parse_buffer::{ParseBuffer, ParseError},
};

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NamedGroup {
    
    Secp256r1,
    Secp384r1,
    Secp521r1,
    X25519,
    X448,

    Ffdhe2048,
    Ffdhe3072,
    Ffdhe4096,
    Ffdhe6144,
    Ffdhe8192,

    X25519MLKEM768,
    SecP256r1MLKEM768,
    SecP384r1MLKEM1024,
}

impl NamedGroup {
    pub fn parse(buf: &mut ParseBuffer) -> Result<Self, ParseError> { panic!("STUB: not implemented") }

    pub fn as_u16(self) -> u16 { panic!("STUB: not implemented") }

    pub fn encode(self, buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SupportedGroups<const N: usize> {
    pub supported_groups: Vec<NamedGroup, N>,
}

impl<const N: usize> SupportedGroups<N> {
    pub fn parse(buf: &mut ParseBuffer) -> Result<Self, ParseError> { panic!("STUB: not implemented") }

    pub fn encode(&self, buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}
