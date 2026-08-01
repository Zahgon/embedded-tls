use crate::TlsError;
use heapless::{CapacityError, Vec};

#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ParseError {
    InsufficientBytes,
    InsufficientSpace,
    InvalidData,
}

pub struct ParseBuffer<'b> {
    pos: usize,
    buffer: &'b [u8],
}

impl<'b> From<&'b [u8]> for ParseBuffer<'b> {
    fn from(val: &'b [u8]) -> Self { panic!("STUB: not implemented") }
}

impl<'b, const N: usize> From<ParseBuffer<'b>> for Result<Vec<u8, N>, CapacityError> {
    fn from(val: ParseBuffer<'b>) -> Self { panic!("STUB: not implemented") }
}

impl<'b> ParseBuffer<'b> {
    pub fn new(buffer: &'b [u8]) -> Self { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

    pub fn offset(&self) -> usize { panic!("STUB: not implemented") }

    pub fn as_slice(&self) -> &'b [u8] { panic!("STUB: not implemented") }

    pub fn slice(&mut self, len: usize) -> Result<ParseBuffer<'b>, ParseError> { panic!("STUB: not implemented") }

    pub fn read_u8(&mut self) -> Result<u8, ParseError> { panic!("STUB: not implemented") }

    pub fn read_u16(&mut self) -> Result<u16, ParseError> { panic!("STUB: not implemented") }

    pub fn read_u24(&mut self) -> Result<u32, ParseError> { panic!("STUB: not implemented") }

    pub fn read_u32(&mut self) -> Result<u32, ParseError> { panic!("STUB: not implemented") }

    pub fn fill(&mut self, dest: &mut [u8]) -> Result<(), ParseError> { panic!("STUB: not implemented") }

    pub fn copy<const N: usize>(
        &mut self,
        dest: &mut Vec<u8, N>,
        num_bytes: usize,
    ) -> Result<(), ParseError> { panic!("STUB: not implemented") }

    pub fn read_list<T, const N: usize>(
        &mut self,
        data_length: usize,
        read: impl Fn(&mut ParseBuffer<'b>) -> Result<T, ParseError>,
    ) -> Result<Vec<T, N>, ParseError> { panic!("STUB: not implemented") }
}

impl From<ParseError> for TlsError {
    fn from(e: ParseError) -> Self { panic!("STUB: not implemented") }
}
