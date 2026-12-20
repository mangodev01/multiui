use crate::{backend::RenderCmd, graphics::{Color, Rect, U8Color}, ui::Ui};

pub struct DrawList<'a> {
	pub ui: &'a mut Ui
}

impl<'a> DrawList<'a> {
	/// draw a circle (0..=1 rgba)
	pub fn circle(&'a mut self, origin: glam::Vec2, radius: f64, color: Color) -> &'a mut DrawList<'a> {
		self.ui.render_queue.push_back(RenderCmd::Circle { origin, radius, color });
		self
	}

	/// draw a circle (0..=255 rgba)
	pub fn circle_u8(&'a mut self, origin: glam::Vec2, radius: f64, color: U8Color) -> &'a mut DrawList<'a> {
		self.ui.render_queue.push_back(RenderCmd::Circle { origin, radius, color: color.to_f64() });
		self
	}

	/// draw a rectangle
	pub fn rect(&'a mut self, rect: Rect, color: Color) -> &'a mut DrawList<'a> {
		self.ui.render_queue.push_back(RenderCmd::Rect { rect, color });
		self
	}

	/// draw a rectangle using color `b` if hovered, and `a` otherwise
	pub fn hover_rect(&'a mut self, rect: Rect, a: Color, b: Color) -> &'a mut DrawList<'a> {
		let color = if self.ui.hovered(&rect) { b } else { a };

		self.ui.render_queue.push_back(RenderCmd::Rect { rect, color });
		self
	}

	/// whether or not the last drawn primitive is hovered with mouse
	pub fn hovered(&'a self) -> bool {
		let last_drawn = self.ui.render_queue.back();

		if let Some(RenderCmd::Rect { rect, .. }) = last_drawn {
			rect.contains(self.ui.mouse())
		} else {
			false
		}
	}

	// TODO: more
}
