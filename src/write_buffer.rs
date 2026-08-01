use crate::{
    TlsError,
    buffer::CryptoBuffer,
    config::{TLS_RECORD_OVERHEAD, TlsCipherSuite},
    connection::encrypt,
    key_schedule::{ReadKeySchedule, WriteKeySchedule},
    record::{ClientRecord, ClientRecordHeader},
};

pub struct WriteBuffer<'a> {
    buffer: &'a mut [u8],
    pos: usize,
    current_header: Option<ClientRecordHeader>,
}

pub(crate) struct WriteBufferBorrow<'a> {
    buffer: &'a [u8],
    pos: &'a usize,
    current_header: &'a Option<ClientRecordHeader>,
}

pub(crate) struct WriteBufferBorrowMut<'a> {
    buffer: &'a mut [u8],
    pos: &'a mut usize,
    current_header: &'a mut Option<ClientRecordHeader>,
}

impl<'a> WriteBuffer<'a> {
    pub fn new(buffer: &'a mut [u8]) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn reborrow_mut(&mut self) -> WriteBufferBorrowMut<'_> { panic!("STUB: not implemented") }

    pub(crate) fn reborrow(&self) -> WriteBufferBorrow<'_> { panic!("STUB: not implemented") }

    pub fn is_full(&self) -> bool { panic!("STUB: not implemented") }

    pub fn append(&mut self, buf: &[u8]) -> usize { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn contains(&self, header: ClientRecordHeader) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn start_record(&mut self, header: ClientRecordHeader) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub(crate) fn close_record<CipherSuite>(
        &mut self,
        write_key_schedule: &mut WriteKeySchedule<CipherSuite>,
    ) -> Result<&[u8], TlsError>
    where
        CipherSuite: TlsCipherSuite,
    { panic!("STUB: not implemented") }

    pub fn write_record<CipherSuite>(
        &mut self,
        record: &ClientRecord<CipherSuite>,
        write_key_schedule: &mut WriteKeySchedule<CipherSuite>,
        read_key_schedule: Option<&mut ReadKeySchedule<CipherSuite>>,
    ) -> Result<&[u8], TlsError>
    where
        CipherSuite: TlsCipherSuite,
    { panic!("STUB: not implemented") }
}

impl WriteBufferBorrow<'_> {
    fn max_block_size(&self) -> usize { panic!("STUB: not implemented") }

    pub fn is_full(&self) -> bool { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn space(&self) -> usize { panic!("STUB: not implemented") }

    pub fn contains(&self, header: ClientRecordHeader) -> bool { panic!("STUB: not implemented") }
}

impl WriteBufferBorrowMut<'_> {
    fn reborrow(&self) -> WriteBufferBorrow<'_> { panic!("STUB: not implemented") }

    pub fn is_full(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub fn contains(&self, header: ClientRecordHeader) -> bool { panic!("STUB: not implemented") }

    pub fn append(&mut self, buf: &[u8]) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn start_record(&mut self, header: ClientRecordHeader) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn close_record<CipherSuite>(
        &mut self,
        write_key_schedule: &mut WriteKeySchedule<CipherSuite>,
    ) -> Result<&[u8], TlsError>
    where
        CipherSuite: TlsCipherSuite,
    { panic!("STUB: not implemented") }
}

fn start_record(
    buffer: &mut [u8],
    pos: &mut usize,
    current_header: &mut Option<ClientRecordHeader>,
    header: ClientRecordHeader,
) -> Result<(), TlsError> { panic!("STUB: not implemented") }

fn with_buffer(
    buffer: &mut [u8],
    pos: &mut usize,
    op: impl FnOnce(CryptoBuffer) -> Result<CryptoBuffer, TlsError>,
) -> Result<(), TlsError> { panic!("STUB: not implemented") }

fn close_record<'a, CipherSuite>(
    buffer: &'a mut [u8],
    pos: &mut usize,
    current_header: &mut Option<ClientRecordHeader>,
    write_key_schedule: &mut WriteKeySchedule<CipherSuite>,
) -> Result<&'a [u8], TlsError>
where
    CipherSuite: TlsCipherSuite,
{ panic!("STUB: not implemented") }

fn write_record<'a, CipherSuite>(
    buffer: &'a mut [u8],
    pos: &mut usize,
    current_header: &mut Option<ClientRecordHeader>,
    record: &ClientRecord<CipherSuite>,
    write_key_schedule: &mut WriteKeySchedule<CipherSuite>,
    read_key_schedule: Option<&mut ReadKeySchedule<CipherSuite>>,
) -> Result<&'a [u8], TlsError>
where
    CipherSuite: TlsCipherSuite,
{ panic!("STUB: not implemented") }
