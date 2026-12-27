use std::collections::VecDeque;

use crate::{backend::{Backend, RenderQueue}, err, event, win};

/// null backend, useful for testing with `NullBackend::dispatch`
#[derive(Debug)]
pub struct NullBackend {
	pub queued_events: VecDeque<event::Event>,
}

impl Default for NullBackend {
	fn default() -> Self {
		Self { queued_events: VecDeque::new() }
	}
}

impl Backend for NullBackend {
	fn init(&mut self, _spec: &win::WindowSpec) -> err::Result<()> {
		Ok(())
	}

	fn poll(&mut self) -> err::Result<Vec<event::Event>> {
		Ok(self.queued_events.drain(..).collect())
	}

	fn render(&mut self, _queue: &RenderQueue) -> err::Result<()> {
		Ok(())
	}

	fn destroy(&mut self) -> err::Result<()> {
		Ok(())
	}

	fn is_running(&self) -> bool {
		true
	}

	/// manually dispatch an event (to the back of the event queue)
	fn dispatch(&mut self, ev: event::Event) {
		self.queued_events.push_back(ev);
	}

	/// manually dispatch an event (to the front of the event queue)
	fn dispatch_to_front(&mut self, ev: event::Event) {
		self.queued_events.push_front(ev);
	}

	fn define_font(&mut self, handle: crate::id::FontHandle, bytes: &[u8]) {}
}
