use crate::handshake::binder::PskBinder;
use crate::handshake::finished::Finished;
use crate::{TlsError, config::TlsCipherSuite};
use digest::OutputSizeUser;
use digest::generic_array::ArrayLength;
use hmac::{Mac, SimpleHmac};
use sha2::Digest;
use sha2::digest::generic_array::{GenericArray, typenum::Unsigned};

pub type HashOutputSize<CipherSuite> =
    <<CipherSuite as TlsCipherSuite>::Hash as OutputSizeUser>::OutputSize;

pub type IvArray<CipherSuite> = GenericArray<u8, <CipherSuite as TlsCipherSuite>::IvLen>;
pub type KeyArray<CipherSuite> = GenericArray<u8, <CipherSuite as TlsCipherSuite>::KeyLen>;
pub type HashArray<CipherSuite> = GenericArray<u8, HashOutputSize<CipherSuite>>;

type Hkdf<CipherSuite> = hkdf::Hkdf<
    <CipherSuite as TlsCipherSuite>::Hash,
    SimpleHmac<<CipherSuite as TlsCipherSuite>::Hash>,
>;

enum Secret<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    Uninitialized,
    Initialized(Hkdf<CipherSuite>),
}

impl<CipherSuite> Secret<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    fn replace(&mut self, secret: Hkdf<CipherSuite>) { panic!("STUB: not implemented") }

    fn as_ref(&self) -> Result<&Hkdf<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    fn make_expanded_hkdf_label<N: ArrayLength<u8>>(
        &self,
        label: &[u8],
        context_type: ContextType<CipherSuite>,
    ) -> Result<GenericArray<u8, N>, TlsError> { panic!("STUB: not implemented") }
}

pub struct SharedState<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    secret: HashArray<CipherSuite>,
    hkdf: Secret<CipherSuite>,
}

impl<CipherSuite> SharedState<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    fn new() -> Self { panic!("STUB: not implemented") }

    fn initialize(&mut self, ikm: &[u8]) { panic!("STUB: not implemented") }

    fn derive_secret(
        &mut self,
        label: &[u8],
        context_type: ContextType<CipherSuite>,
    ) -> Result<HashArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    fn derived(&mut self) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

pub(crate) struct KeyScheduleState<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    traffic_secret: Secret<CipherSuite>,
    counter: u64,
    key: KeyArray<CipherSuite>,
    iv: IvArray<CipherSuite>,
}

impl<CipherSuite> KeyScheduleState<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    fn new() -> Self { panic!("STUB: not implemented") }

    #[inline]
    pub fn get_key(&self) -> Result<&KeyArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    #[inline]
    pub fn get_iv(&self) -> Result<&IvArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    pub fn get_nonce(&self) -> Result<IvArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    fn calculate_traffic_secret(
        &mut self,
        label: &[u8],
        shared: &mut SharedState<CipherSuite>,
        transcript_hash: &CipherSuite::Hash,
    ) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn increment_counter(&mut self) { panic!("STUB: not implemented") }
}

enum ContextType<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    None,
    Hash(HashArray<CipherSuite>),
}

impl<CipherSuite> ContextType<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    fn transcript_hash(hash: &CipherSuite::Hash) -> Self { panic!("STUB: not implemented") }

    fn empty_hash() -> Self { panic!("STUB: not implemented") }
}

pub struct KeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    shared: SharedState<CipherSuite>,
    client_state: WriteKeySchedule<CipherSuite>,
    server_state: ReadKeySchedule<CipherSuite>,
}

impl<CipherSuite> KeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn transcript_hash(&mut self) -> &mut CipherSuite::Hash { panic!("STUB: not implemented") }

    pub(crate) fn replace_transcript_hash(&mut self, hash: CipherSuite::Hash) { panic!("STUB: not implemented") }

    pub fn as_split(
        &mut self,
    ) -> (
        &mut WriteKeySchedule<CipherSuite>,
        &mut ReadKeySchedule<CipherSuite>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn write_state(&mut self) -> &mut WriteKeySchedule<CipherSuite> { panic!("STUB: not implemented") }

    pub(crate) fn read_state(&mut self) -> &mut ReadKeySchedule<CipherSuite> { panic!("STUB: not implemented") }

    pub fn create_client_finished(
        &self,
    ) -> Result<Finished<HashOutputSize<CipherSuite>>, TlsError> { panic!("STUB: not implemented") }

    fn get_nonce(counter: u64, iv: &IvArray<CipherSuite>) -> IvArray<CipherSuite> { panic!("STUB: not implemented") }

    fn pad<N: ArrayLength<u8>>(input: &[u8]) -> GenericArray<u8, N> { panic!("STUB: not implemented") }

    fn zero() -> HashArray<CipherSuite> { panic!("STUB: not implemented") }

    pub fn initialize_early_secret(&mut self, psk: Option<&[u8]>) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn initialize_handshake_secret(&mut self, ikm: &[u8]) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    pub fn initialize_master_secret(&mut self) -> Result<(), TlsError> { panic!("STUB: not implemented") }

    fn calculate_traffic_secrets(
        &mut self,
        client_label: &[u8],
        server_label: &[u8],
    ) -> Result<(), TlsError> { panic!("STUB: not implemented") }
}

impl<CipherSuite> Default for KeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub struct WriteKeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    state: KeyScheduleState<CipherSuite>,
    binder_key: Secret<CipherSuite>,
}
impl<CipherSuite> WriteKeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    pub(crate) fn increment_counter(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn get_key(&self) -> Result<&KeyArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    pub(crate) fn get_nonce(&self) -> Result<IvArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    pub fn create_psk_binder(
        &self,
        transcript_hash: &CipherSuite::Hash,
    ) -> Result<PskBinder<HashOutputSize<CipherSuite>>, TlsError> { panic!("STUB: not implemented") }
}

pub struct ReadKeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    state: KeyScheduleState<CipherSuite>,
    transcript_hash: CipherSuite::Hash,
}

impl<CipherSuite> ReadKeySchedule<CipherSuite>
where
    CipherSuite: TlsCipherSuite,
{
    pub(crate) fn increment_counter(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn transcript_hash(&mut self) -> &mut CipherSuite::Hash { panic!("STUB: not implemented") }

    pub(crate) fn get_key(&self) -> Result<&KeyArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    pub(crate) fn get_nonce(&self) -> Result<IvArray<CipherSuite>, TlsError> { panic!("STUB: not implemented") }

    pub fn verify_server_finished(
        &self,
        finished: &Finished<HashOutputSize<CipherSuite>>,
    ) -> Result<bool, TlsError> { panic!("STUB: not implemented") }
}
