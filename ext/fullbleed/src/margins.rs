use magnus::{function, method, prelude::*, Error, Ruby};
use magnus::scan_args::{get_kwargs, scan_args};
use fullbleed::{Margins, Pt};

#[magnus::wrap(class = "Fullbleed::Margins", free_immediately, size)]
pub struct RbMargins {
    pub inner: Margins,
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

pub fn parse_margins_from_kwargs(args: &[magnus::Value]) -> Result<Margins, Error> {
    let parsed = scan_args::<(), (), (), (), _, ()>(args)?;
    let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
        parsed.keywords,
        &[],
        &["top", "right", "bottom", "left"],
    )?;
    let (top, right, bottom, left) = kwargs.optional;
    Ok(Margins {
        top: Pt::from_f32(top.unwrap_or(0.0) as f32),
        right: Pt::from_f32(right.unwrap_or(0.0) as f32),
        bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
        left: Pt::from_f32(left.unwrap_or(0.0) as f32),
    })
}

pub fn define_margins(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let margins_class = module.define_class("Margins", ruby.class_object())?;
    margins_class.define_singleton_method("new", function!(RbMargins::new, -1))?;
    margins_class.define_singleton_method("all", function!(RbMargins::all, 1))?;
    margins_class.define_method("top", method!(RbMargins::top, 0))?;
    margins_class.define_method("right", method!(RbMargins::right, 0))?;
    margins_class.define_method("bottom", method!(RbMargins::bottom, 0))?;
    margins_class.define_method("left", method!(RbMargins::left, 0))?;
    Ok(())
}
