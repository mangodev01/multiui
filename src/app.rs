use crate::{event::Event, ui::Ui};

pub trait App: std::fmt::Debug {
	fn setup(&mut self, _ui: &mut Ui) {}
	fn update(&mut self, _ui: &mut Ui) {}
	fn event(&mut self, _ui: &mut Ui, _ev: &Event) {}
	fn destroy(&mut self) {}
}

