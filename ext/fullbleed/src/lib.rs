use magnus::{function, method, prelude::*, Error, Ruby};
use fullbleed::{Size, Pt};

#[magnus::wrap(class = "Fullbleed::Size", free_immediately, size)]
struct RbSize {
    inner: Size,
}

impl RbSize {
    fn new(width: f64, height: f64) -> Self {
        Self {
            inner: Size {
                width: Pt::from_f32(width as f32),
                height: Pt::from_f32(height as f32),
            },
        }
    }

    fn a4() -> Self {
        Self { inner: Size::a4() }
    }

    fn letter() -> Self {
        Self { inner: Size::letter() }
    }

    fn from_mm(width: f64, height: f64) -> Self {
        Self {
            inner: Size::from_mm(width as f32, height as f32),
        }
    }

    fn width(&self) -> f64 {
        self.inner.width.to_f32() as f64
    }

    fn height(&self) -> f64 {
        self.inner.height.to_f32() as f64
    }
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Fullbleed")?;

    // Size
    let size_class = module.define_class("Size", ruby.class_object())?;
    size_class.define_singleton_method("new", function!(RbSize::new, 2))?;
    size_class.define_singleton_method("a4", function!(RbSize::a4, 0))?;
    size_class.define_singleton_method("letter", function!(RbSize::letter, 0))?;
    size_class.define_singleton_method("from_mm", function!(RbSize::from_mm, 2))?;
    size_class.define_method("width", method!(RbSize::width, 0))?;
    size_class.define_method("height", method!(RbSize::height, 0))?;

    Ok(())
}
