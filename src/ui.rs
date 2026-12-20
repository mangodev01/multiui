use std::collections::HashSet;

use indexmap::IndexMap;

use crate::{backend::RenderQueue, drawlist::DrawList, graphics, id, key, widget};

#[derive(Default)]
pub struct Ui {
	pub widgets: IndexMap<id::Id, Box<dyn widget::Widget>>,
	pub render_queue: RenderQueue,
	pub mouse_pos: glam::Vec2,
	pub keys_down: HashSet<key::Key>,
}

impl Ui {
	pub fn add<W: widget::Widget + 'static>(&mut self, id: impl Into<id::Id>, widget: W) {
		let id = id.into();

		if let Some(orig_widget) = self.widgets.get(&id) {
			if cfg!(debug_assertions) {
				eprintln!("[multiui] duplicate widget id {} (original: {}, duplicate: {})", id, orig_widget.type_name(), widget.type_name());
			}

			return;
		}

		self.widgets.insert(id, Box::new(widget));
	}

	pub(crate) fn set_mouse(&mut self, pos: glam::Vec2) {
		self.mouse_pos = pos;
	}

	pub(crate) fn set_key_down(&mut self, key: key::Key) {
		self.keys_down.insert(key);
	}

	pub(crate) fn set_key_up(&mut self, key: key::Key) {
		self.keys_down.remove(&key);
	}

	pub fn hovered(&mut self, rect: &graphics::Rect) -> bool {
		rect.contains(self.mouse_pos)
	}

	/// returns whether or not key(s) is(are) currently held down
	pub fn key(&self, key: impl Into<key::KeyCombo>) -> bool {
		let combo = key.into();

		match combo.mode {
			key::ComboMode::Any => {
				combo.keys.iter().any(|k| self.keys_down.contains(k))
			},
			key::ComboMode::All => {
				combo.keys.iter().all(|k| self.keys_down.contains(k))
			},
		}
	}

	pub fn mouse(&self) -> glam::Vec2 {
		self.mouse_pos
	}

	pub fn draw<'a>(&'a mut self) -> DrawList<'a> {
		DrawList { ui: self }
	}

	/// clear widgets
	/// should only really be used internally after each frame, only call this if you know what
	/// you're doing
	pub fn clear(&mut self) {
		self.widgets.clear();
		self.render_queue.clear();
	}
}
