use magnus::{function, method, prelude::*, Error, Ruby};
use magnus::scan_args::{get_kwargs, scan_args};
use fullbleed::{Margins, Size, Pt};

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

#[magnus::wrap(class = "Fullbleed::Margins", free_immediately, size)]
struct RbMargins {
    inner: Margins,
}

impl RbMargins {
    fn new(args: &[magnus::Value]) -> Result<Self, Error> {
        let args = scan_args::<(), (), (), (), _, ()>(args)?;
        let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
            args.keywords,
            &[],
            &["top", "right", "bottom", "left"],
        )?;
        let (top, right, bottom, left) = kwargs.optional;
        Ok(Self {
            inner: Margins {
                top: Pt::from_f32(top.unwrap_or(0.0) as f32),
                right: Pt::from_f32(right.unwrap_or(0.0) as f32),
                bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
                left: Pt::from_f32(left.unwrap_or(0.0) as f32),
            },
        })
    }

    fn all(value: f64) -> Self {
        Self {
            inner: Margins::all(value as f32),
        }
    }

    fn top(&self) -> f64 {
        self.inner.top.to_f32() as f64
    }

    fn right(&self) -> f64 {
        self.inner.right.to_f32() as f64
    }

    fn bottom(&self) -> f64 {
        self.inner.bottom.to_f32() as f64
    }

    fn left(&self) -> f64 {
        self.inner.left.to_f32() as f64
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

    // Margins
    let margins_class = module.define_class("Margins", ruby.class_object())?;
    margins_class.define_singleton_method("new", function!(RbMargins::new, -1))?;
    margins_class.define_singleton_method("all", function!(RbMargins::all, 1))?;
    margins_class.define_method("top", method!(RbMargins::top, 0))?;
    margins_class.define_method("right", method!(RbMargins::right, 0))?;
    margins_class.define_method("bottom", method!(RbMargins::bottom, 0))?;
    margins_class.define_method("left", method!(RbMargins::left, 0))?;

    Ok(())
}
