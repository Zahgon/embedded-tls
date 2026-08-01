
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushPolicy {
    
    Relaxed,

    Strict,
}

impl FlushPolicy {
    
    pub fn flush_transport(&self) -> bool { panic!("STUB: not implemented") }
}

impl Default for FlushPolicy {
    
    fn default() -> Self { panic!("STUB: not implemented") }
}
