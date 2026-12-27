use std::{collections::HashSet, io::Cursor, sync::Arc};

use indexmap::IndexMap;

use crate::{drawlist::DrawList, event, graphics, id, key, render::RenderQueue, widget};

pub struct Ui {
	pub widgets: IndexMap<id::Id, Box<dyn widget::Widget>>,
	pub render_queue: RenderQueue,
	pub mouse_pos: glam::Vec2,
	pub keys_down: HashSet<key::Key>,
    pub(crate) last_font: id::FontHandle,
	pub(crate) font_bytes: indexmap::IndexMap<id::FontHandle, Arc<[u8]>>,
	pub(crate) callbacks: Vec<Box<dyn FnMut(&event::Event)>>,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            widgets: IndexMap::default(),
            render_queue: RenderQueue::default(),
            mouse_pos: glam::Vec2::new(-1., -1.),
            keys_down: HashSet::default(),
            last_font: id::FontHandle(-1),
			font_bytes: indexmap::IndexMap::new(),
			callbacks: vec![]
        }
    }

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

	/// returns whether or not a key combo is currently held down
	///
	/// example
	/// ```rust
	/// if ui.key(Key::Ctrl & Key::Q) {
	///		std::process::exit(0);
	/// }
	/// ```
	pub fn down(&self, key: impl Into<key::KeyCombo>) -> bool {
		key.into().check(&self.keys_down)
	}

	#[deprecated(note = "use down instead")]
	pub fn key(&self, key: impl Into<key::KeyCombo>) -> bool {
		self.down(key)
	}

	pub fn mouse(&self) -> glam::Vec2 {
		self.mouse_pos
	}

	pub fn draw<'a>(&'a mut self) -> DrawList<'a> {
		DrawList { ui: self, last_text_end: glam::Vec2::ZERO }
	}

    /// defines a font
    pub fn define_font(&mut self, bytes: &[u8]) -> id::FontHandle {
		let handle = self.last_font.next();

		self.font_bytes.insert(handle, bytes.into());

		handle
    }

	/// register an event listener
	///
	/// example
	/// ```rust
	/// ui.on::<MouseDown>(|btn| {
	///		println!("mouse button {btn:?} down");
	/// });
	/// ```
	pub fn on<E: event::EventType>(&mut self, mut cb: impl FnMut(E::Args) + 'static) {
		self.callbacks.push(Box::new(move |ev| {
			if let Some(args) = E::extract(&ev) {
				cb(args);
			}
		}));
	}

	/// clear widgets
	/// should only really be used internally after each frame, only call this if you know what
	/// you're doing
	pub fn clear(&mut self) {
		self.widgets.clear();
		self.render_queue.clear();
	}
}
