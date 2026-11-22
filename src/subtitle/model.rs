#[derive(Clone,Debug)]
pub struct Subtitle {
    pub index: u32,
    pub start: u64,
    pub end: u64,
    pub text: String,
}