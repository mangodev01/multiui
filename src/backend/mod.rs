pub mod winit;
pub mod null;

pub use null::*;
pub use winit::*;

use std::collections::VecDeque;
use std::fmt;

use crate::{err, event, graphics, id, win};

#[derive(Debug, Clone)]
pub enum ShaderType {
	/// vertex shader
	Vert,

	/// fragment shader
	Frag
}


impl fmt::Display for ShaderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Vert => writeln!(f, "vertex"),
			Self::Frag => writeln!(f, "fragment")
		}
    }
}

#[derive(Debug, Clone)]
pub enum BackendError {
	InitError(String),
	CreateWindowError(String),
	PollEventError(String),
	ShaderCompilationError(ShaderType, String),
	ShaderProgramLinkingError(String),
	VertexGenerationError(String),
	RenderError(String),
	DestroyWindowError(String),
	UnsupportedOperationError(String),
	OtherError(String),
}

impl fmt::Display for BackendError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			BackendError::InitError(desc) => writeln!(f, "failed to init: {}", desc),
			BackendError::CreateWindowError(desc) => writeln!(f, "failed to create window: {}", desc),
			BackendError::PollEventError(desc) => writeln!(f, "failed to poll event: {}", desc),
			BackendError::ShaderCompilationError(ty, desc) => writeln!(f, "failed to compile {} shader: {}", ty, desc),
			BackendError::ShaderProgramLinkingError(desc) => writeln!(f, "failed to link shader program: {}", desc),
			BackendError::VertexGenerationError(desc) => writeln!(f, "failed to generate vertices: {}", desc),
			BackendError::RenderError(desc) => writeln!(f, "failed to render: {}", desc),
			BackendError::DestroyWindowError(desc) => writeln!(f, "failed to destroy window: {}", desc),
			BackendError::UnsupportedOperationError(desc) => {
				writeln!(f, "unsupported operation: {}", desc)
			}
			BackendError::OtherError(desc) => writeln!(f, "{}", desc),
		}
	}
}

impl std::error::Error for BackendError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		None
	}

	fn description(&self) -> &str {
		"description() is deprecated; use Display"
	}

	fn cause(&self) -> Option<&dyn std::error::Error> {
		self.source()
	}
}

#[derive(Debug, Clone)]
pub enum RenderCmd {
	Rect {
		rect: graphics::Rect,
		color: graphics::Color
	},
	Text {
		/// the text itself
		text: String,

		/// text start position (top-left origin)
		pos: glam::Vec2,

		/// font id
		font: id::FontId,

		/// font size
		size: f64,

		/// font color
		color: graphics::Color
	},
	// TODO: image
	Circle {
		/// origin of said circle
		origin: glam::Vec2,

		/// radius of the circle
		radius: f64,

		/// color of the circle
		color: graphics::Color
	},
	PushClip {
		area: graphics::Rect
	},
	PopClip,
}

pub type RenderQueue = VecDeque<RenderCmd>;

/// graphics backend for multiui (handles platform-specific windowing and rendering)
pub trait Backend {
	/// init the backend (do stuff like creating the window, initializing rendering context, etc.)
	fn init(&mut self, spec: &win::WindowSpec) -> err::Result<()>;

	/// poll for events and convert them to platform-agnostic equivalents
	fn poll(&mut self) -> err::Result<Vec<event::Event>>;

	/// render all the commands in the render queue
	fn render(&mut self, queue: &RenderQueue) -> err::Result<()>;

	/// shutdown the backend
	fn destroy(&mut self) -> err::Result<()>;

	/// manually dispatch an event (to the back of the event queue)
	fn dispatch(&mut self, ev: event::Event);

	/// manually dispatch an event (to the front of the event queue)
	fn dispatch_to_front(&mut self, ev: event::Event);

	/// whether or not the application should be running
	fn is_running(&self) -> bool;
}
