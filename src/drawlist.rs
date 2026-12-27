use crate::{graphics::{Color, Rect, U8Color}, id, render::RenderCmd, ui::Ui};

pub struct DrawList<'a> {
	pub ui: &'a mut Ui,
	pub(crate) last_text_end: glam::Vec2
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

    /// draw an image
    pub fn image(&'a mut self, id: impl Into<id::ImageId>, bytes: &'a [u8], rect: Rect) -> &'a mut DrawList<'a> {
        self.ui.render_queue.push_back(RenderCmd::Image { 
            id: id.into(),
            rect,
            bytes: bytes.into()
        });
        self
    }

    /// draw some text 
    ///
    /// see also
    /// - [`ui::Ui::define_font`]
    pub fn text(&'a mut self, font_handle: id::FontHandle, pos: glam::Vec2, size: f64, color: Color, text: impl Into<String>) -> &'a mut DrawList<'a> {
        self.ui.render_queue.push_back(RenderCmd::Text {
            text: text.into(),
            font_handle,
            pos: pos,
            size,
            color,
        });

        self
    }

	pub fn last_text_end(&self) -> glam::Vec2 {
		self.last_text_end
	}

	/// whether or not the last drawn primitive is hovered with mouse
	pub fn hovered(&'a self) -> bool {
		let last_drawn = self.ui.render_queue.back();

		if let Some(RenderCmd::Rect { rect, .. }) = last_drawn {
			rect.contains(self.ui.mouse())
        } else if let Some(RenderCmd::Image { rect, .. }) = last_drawn {
			rect.contains(self.ui.mouse())
		} else if let Some(RenderCmd::Circle { origin, radius, .. }) = last_drawn {
            self.ui.mouse().distance_squared(*origin) as f64 <= radius * radius
		} else {
            false
        }
	}

	// TODO: more
}
