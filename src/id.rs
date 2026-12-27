pub type Id = String;
pub type ImageId = String;

/// handle to a font (doesn't contain the actual font data)
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct FontHandle(pub(crate) i64);

impl FontHandle {
    pub(crate) fn next(&self) -> Self {
        Self(self.0+1)
    }
}

/// default implementation for font handle (returns an invalid font handle that cant be used for
/// rendering)
impl Default for FontHandle {
    fn default() -> Self {
        Self(-1)
    }
}
