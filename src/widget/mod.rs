pub mod button;

pub use button::*;

use crate::ui::Ui;

pub trait Widget {
	fn render(&self, ui: &mut Ui);

	fn type_name(&self) -> &'static str {
		std::any::type_name::<Self>()
	}
}
