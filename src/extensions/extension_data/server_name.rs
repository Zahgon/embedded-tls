use heapless::Vec;

use crate::{
    TlsError,
    buffer::CryptoBuffer,
    extensions::ExtensionType,
    parse_buffer::{ParseBuffer, ParseError},
};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NameType {
    HostName = 0,
}

impl NameType {
    pub fn parse(buf: &mut ParseBuffer) -> Result<Self, ParseError> { panic!("STUB: not implemented") }

    pub fn encode(self, buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ServerName<'a> {
    pub name_type: NameType,
    pub name: &'a str,
}

impl<'a> ServerName<'a> {
    pub fn parse(buf: &mut ParseBuffer<'a>) -> Result<ServerName<'a>, ParseError> { panic!("STUB: not implemented") }

    pub fn encode(&self, buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ServerNameList<'a, const N: usize> {
    pub names: Vec<ServerName<'a>, N>,
}

impl<'a> ServerNameList<'a, 1> {
    pub fn single(server_name: &'a str) -> Self { panic!("STUB: not implemented") }
}

impl<'a, const N: usize> ServerNameList<'a, N> {
    #[allow(dead_code)]
    pub const EXTENSION_TYPE: ExtensionType = ExtensionType::ServerName;

    pub fn parse(buf: &mut ParseBuffer<'a>) -> Result<ServerNameList<'a, N>, ParseError> { panic!("STUB: not implemented") }

    pub fn encode(&self, buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ServerNameResponse;

impl ServerNameResponse {
    pub fn parse(buf: &mut ParseBuffer) -> Result<Self, ParseError> { panic!("STUB: not implemented") }

    #[allow(clippy::unused_self, clippy::unnecessary_wraps)]
    pub fn encode(&self, _buf: &mut CryptoBuffer) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}
