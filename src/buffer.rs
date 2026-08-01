use crate::TlsError;
use aes_gcm::Error;
use aes_gcm::aead::Buffer;

pub struct CryptoBuffer<'b> {
    buf: &'b mut [u8],
    offset: usize,
    len: usize,
}

impl<'b> CryptoBuffer<'b> {
    #[allow(dead_code)]
    pub(crate) fn empty() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn wrap(buf: &'b mut [u8]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn wrap_with_pos(buf: &'b mut [u8], pos: usize) -> Self { panic!("STUB: not implemented") }

    pub fn push(&mut self, b: u8) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn push_u16(&mut self, num: u16) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn push_u24(&mut self, num: u32) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn push_u32(&mut self, num: u32) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn set(&mut self, idx: usize, val: u8) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn set_u16(&mut self, idx: usize, val: u16) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn set_u24(&mut self, idx: usize, val: u32) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn as_mut_slice(&mut self) -> &mut [u8] { panic!("STUB: not implemented") }

    pub fn as_slice(&self) -> &[u8] { panic!("STUB: not implemented") }

    fn extend_internal(&mut self, other: &[u8]) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn space(&self) -> usize { panic!("STUB: not implemented") }

    pub fn extend_from_slice(&mut self, other: &[u8]) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn truncate_internal(&mut self, len: usize) { panic!("STUB: not implemented") }

    pub fn truncate(&mut self, len: usize) { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn release(self) -> (&'b mut [u8], usize, usize) { panic!("STUB: not implemented") }

    pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub fn forward(self) -> CryptoBuffer<'b> { panic!("STUB: not implemented") }

    pub fn rewind(self) -> CryptoBuffer<'b> { panic!("STUB: not implemented") }

    pub(crate) fn offset(self, offset: usize) -> CryptoBuffer<'b> { panic!("STUB: not implemented") }

    pub fn with_u8_length<R>(
        &mut self,
        op: impl FnOnce(&mut Self) -> Result<R, TlsError>,
    ) -> Result<R, TlsError> { panic!("STUB: not implemented") }

    pub fn with_u16_length<R>(
        &mut self,
        op: impl FnOnce(&mut Self) -> Result<R, TlsError>,
    ) -> Result<R, TlsError> { panic!("STUB: not implemented") }

    pub fn with_u24_length<R>(
        &mut self,
        op: impl FnOnce(&mut Self) -> Result<R, TlsError>,
    ) -> Result<R, TlsError> { panic!("STUB: not implemented") }
}

impl AsRef<[u8]> for CryptoBuffer<'_> {
    fn as_ref(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl AsMut<[u8]> for CryptoBuffer<'_> {
    fn as_mut(&mut self) -> &mut [u8] { panic!("STUB: not implemented") }
}

impl Buffer for CryptoBuffer<'_> {
    fn extend_from_slice(&mut self, other: &[u8]) -> Result<(), Error> { panic!("STUB: not implemented") }

    fn truncate(&mut self, len: usize) { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod test {
    use super::CryptoBuffer;

    #[test]
    fn encode() {
        let mut buf1 = [0; 4];
        let mut c = CryptoBuffer::wrap(&mut buf1);
        c.push_u24(1027).unwrap();

        let mut buf2 = [0; 4];
        let mut c = CryptoBuffer::wrap(&mut buf2);
        c.push_u24(0).unwrap();
        c.set_u24(0, 1027).unwrap();

        assert_eq!(buf1, buf2);

        let decoded = u32::from_be_bytes([0, buf1[0], buf1[1], buf1[2]]);
        assert_eq!(1027, decoded);
    }

    #[test]
    fn offset_calc() {
        let mut buf = [0; 8];
        let mut c = CryptoBuffer::wrap(&mut buf);
        c.push(1).unwrap();
        c.push(2).unwrap();
        c.push(3).unwrap();

        assert_eq!(&[1, 2, 3], c.as_slice());

        let l = c.len();
        let mut c = c.offset(l);

        c.push(4).unwrap();
        c.push(5).unwrap();
        c.push(6).unwrap();

        assert_eq!(&[4, 5, 6], c.as_slice());

        let mut c = c.offset(0);

        c.push(7).unwrap();
        c.push(8).unwrap();

        assert_eq!(&[1, 2, 3, 4, 5, 6, 7, 8], c.as_slice());

        let mut c = c.offset(6);
        c.set(0, 14).unwrap();
        c.set(1, 15).unwrap();

        let c = c.offset(0);
        assert_eq!(&[1, 2, 3, 4, 5, 6, 14, 15], c.as_slice());

        let mut c = c.offset(4);
        c.truncate(0);
        c.extend_from_slice(&[10, 11, 12, 13]).unwrap();
        assert_eq!(&[10, 11, 12, 13], c.as_slice());

        let c = c.offset(0);
        assert_eq!(&[1, 2, 3, 4, 10, 11, 12, 13], c.as_slice());
    }
}
