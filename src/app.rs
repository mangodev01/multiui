use crate::ui::Ui;

pub trait App: std::fmt::Debug {
	fn setup(&mut self, _ui: &mut Ui) {}
	fn update(&mut self, _ui: &mut Ui) {}
	fn destroy(&mut self) {}
}

