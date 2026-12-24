use std::fmt;

use crate::backend;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
	ImageLoad(image::ImageError),
    ImageFormatGuess(std::io::Error),
	Backend(backend::BackendError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Error::ImageLoad(e) => writeln!(f, "failed to load image: {}", e),
            Error::ImageFormatGuess(e) => writeln!(f, "failed to guess image's format: {}", e),
			Error::Backend(backend) => writeln!(f, "{}", backend)
		}
    }
}

impl std::error::Error for Error {
	#[allow(unreachable_patterns)]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			Error::ImageLoad(e) => Some(e),
            Error::ImageFormatGuess(e) => Some(e),
			_ => None
		}
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}
