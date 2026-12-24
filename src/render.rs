use crate::graphics;
use crate::id;
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone)]
pub enum RenderCmd {
	Rect {
		rect: graphics::Rect,
		color: graphics::Color
	},
    Image {
        id: id::ImageId,
        rect: graphics::Rect,
        bytes: Arc<[u8]>,
    },
	Text {
		/// the text itself
		text: String,

		/// text start position (top-left origin)
		pos: glam::Vec2,

		/// font size
		size: f64,

		/// font color
		color: graphics::Color,

        /// handle to the font
        font_handle: id::FontHandle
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
