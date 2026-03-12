use magnus::{function, method, prelude::*, Error, Ruby};
use fullbleed::FullBleed;

use crate::builder::RbBuilder;

#[magnus::wrap(class = "Fullbleed::Engine", free_immediately, size)]
pub struct RbEngine {
    pub inner: FullBleed,
}

impl RbEngine {
    fn builder() -> RbBuilder {
        RbBuilder::new()
    }

    fn render_to_buffer(&self, html: String, css: String) -> Result<magnus::RString, Error> {
        let ruby = Ruby::get().unwrap();
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        let bytes = self.inner.render_to_buffer(&html, &css).map_err(|e| {
            Error::new(error_class, format!("Render error: {}", e))
        })?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_to_file(&self, html: String, css: String, path: String) -> Result<(), Error> {
        let ruby = Ruby::get().unwrap();
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        self.inner
            .render_to_file(&html, &css, &path)
            .map_err(|e| {
                Error::new(error_class, format!("Render error: {}", e))
            })?;
        Ok(())
    }
}

pub fn define_engine(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let engine_class = module.define_class("Engine", ruby.class_object())?;
    engine_class.define_singleton_method("builder", function!(RbEngine::builder, 0))?;
    engine_class.define_method("render_to_buffer", method!(RbEngine::render_to_buffer, 2))?;
    engine_class.define_method("render_to_file", method!(RbEngine::render_to_file, 3))?;
    Ok(())
}
