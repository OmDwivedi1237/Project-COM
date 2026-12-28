/// Who asks. Put into the request by the way in, never read from a header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    Window,
    Phone,
}
