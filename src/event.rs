use std::path::PathBuf;

use glam::{IVec2, UVec2, Vec2};

use crate::key;

#[macro_export]
macro_rules! marker_traited_enum {
    (
        $trait:ident;
        $(#[$enum_attr:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_attr:meta])*
                $variant:ident $( {
                    $(
                        $(#[$field_attr:meta])*
                        $field:ident : $ty:ty
                    ),* $(,)?
                } )?
            ),* $(,)?
            $(,)?
        }
    ) => {
        $(#[$enum_attr])*
        $vis enum $name {
            $(
                $(#[$variant_attr])*
                $variant $( {
                    $(
                        $(#[$field_attr])*
                        $field: $ty
                    ),*
                } )?
            ),*
        }

        $vis trait $trait {
            type Args;

            fn extract(event: &$name) -> Option<Self::Args>;
        }

        $(
            $(#[$variant_attr])*
            $vis struct $variant;

            impl $trait for $variant {
                type Args = marker_traited_enum!(@args $($($field: $ty),*)?);

                fn extract(event: &$name) -> Option<Self::Args> {
                    match event {
                        $name::$variant $({ $($field),* })? => {
                            Some(marker_traited_enum!(@values $($($field),*)?))
                        }
                        _ => None,
                    }
                }
            }
        )*
    };

    (@args) => { () };
    (@args $field:ident : $ty:ty) => { $ty };
    (@args $first:ident : $first_ty:ty, $($field:ident : $ty:ty),+) => {
        ($first_ty, $($ty,)+)
    };

    (@values) => { () };
    (@values $field:ident) => { $field.clone() };
    (@values $first:ident, $($field:ident),+) => {
        ($first.clone(), $($field.clone(),)+)
    };
}

marker_traited_enum! {
	EventType;

	#[derive(Debug, Clone)]
	pub enum Event {
		/// window resized
		Resized { 
			pos: UVec2,
		},

		/// window moved
		Moved {
			/// new window position (absolute)
			pos: IVec2
		},

		/// window was focused
		Focused,

		/// window lost focus
		LostFocus,

		/// window should close
		ShouldClose,

		// === mouse ===
		/// mouse moved
		MouseMoved {
			// relative to window origin (top-left)
			pos: Vec2
		},

		/// mouse button is down
		MouseDown {
			/// mouse button that is down
			btn: key::MouseButton
		},

		/// mouse button up
		MouseUp {
			/// mouse button that is up
			btn: key::MouseButton
		},

		/// mouse was scrolled
		MouseScroll {
			/// scroll amount (x=horizontal scroll, y=vertical scroll)
			delta: Vec2
		},

		/// keyboard key down
		KeyDown {
			key: key::Key
		},

		/// keyboard key up
		KeyUp {
			key: key::Key
		},

		/// char typed on keyboard
		CharTyped {
			char: char
		},

		/// text typed (eg. pasted from clipboard)
		TextTyped {
			text: String
		},

		/// file hovered onto the window
		HoveredFile {
			path: PathBuf
		},

		/// file dropped onto the window
		DroppedFile {
			path: PathBuf
		},

		/// file hover onto window canceled
		HoveredFileCanceled,

		/// window occluded/unoccluded (aka hidden/visible)
		Occluded {
			occluded: bool
		}
	}
}
