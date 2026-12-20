use std::fmt;

#[derive(Debug, Clone)]
pub struct Rect {
	/// a (min)
	pub a: glam::Vec2,
	/// b (max)
	pub b: glam::Vec2,
}

#[derive(Debug, Clone)]
pub struct Color {
	/// red 0..=1
	pub r: f64,

	/// green 0..=1
	pub g: f64,

	/// blue 0..=1
	pub b: f64,

	/// alpha 0..=1
	pub a: f64
}

#[derive(Debug, Clone)]
pub struct U8Color {
	/// red 0..=255
	pub r: u8,

	/// green 0..=255
	pub g: u8,

	/// blue 0..=255
	pub b: u8,

	/// alpha 0..=255
	pub a: u8
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(f, "Color(r={}, g={}, b={}, a={})", self.r, self.g, self.b, self.a)
    }
}

impl Color {
	pub const RED: Self = Self::new(1., 0., 0., 1.);
	pub const GREEN: Self = Self::new(0., 1., 0., 1.);
	pub const BLUE: Self = Self::new(0., 0.0, 1., 1.);
	pub const WHITE: Self = Self::new(1., 1., 1., 1.);
	pub const BLACK: Self = Self::new(0., 0., 0., 1.);

	pub const fn new(r: f64, g: f64, b: f64, a: f64) -> Self {
		Self { r, g, b, a }
	}

	pub fn to_u8(&self) -> U8Color {
		U8Color { r: (self.r * 255f64) as u8, g: (self.r * 255f64) as u8, b: (self.r * 255f64) as u8, a: (self.a * 255f64) as u8 }
	}
}

impl U8Color {
	pub const RED: Self = Self::new(255, 0, 0, 255);
	pub const GREEN: Self = Self::new(0, 255, 0, 255);
	pub const BLUE: Self = Self::new(0, 00, 1, 255);
	pub const WHITE: Self = Self::new(255, 255, 255, 255);
	pub const BLACK: Self = Self::new(0, 0, 0, 255);

	pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
		Self { r, g, b, a }
	}

	pub fn to_f64(&self) -> Color {
		Color { r: (self.r / 255) as f64, g: (self.g / 255) as f64, b: (self.b / 255) as f64, a: (self.a / 255) as f64 }
	}
}

impl Rect {
	pub fn new(ax: f32, ay: f32, bx: f32, by: f32) -> Self {
		let a = glam::Vec2::new(ax, ay);
		let b = glam::Vec2::new(bx, by);

		Self { a, b }
	}

	pub fn from_start_and_size(ax: f32, ay: f32, bx: f32, by: f32) -> Self {
		let start = glam::Vec2::new(ax, ay);
		let size = glam::Vec2::new(bx, by);

		Self { a: start, b: start + size }
	}

	pub fn new_vec2(a: glam::Vec2, b: glam::Vec2) -> Self {
		Self { a, b }
	}

	pub fn from_start_and_size_vec2(start: glam::Vec2, size: glam::Vec2) -> Self {
		Self { a: start, b: start + size }
	}

	pub fn contains(&self, x: glam::Vec2) -> bool {
		let min = self.a.min(self.b);
		let max = self.a.max(self.b);

		x.cmpge(min).all() && x.cmple(max).all()
	}
}

