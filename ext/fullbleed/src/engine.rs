use magnus::{function, method, prelude::*, Error, RArray, Ruby};
use fullbleed::FullBleed;

use crate::builder::RbBuilder;
use crate::convert;

fn get_error_class() -> Result<magnus::ExceptionClass, Error> {
    let ruby = Ruby::get().unwrap();
    let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
    let error_class: magnus::ExceptionClass = module.const_get("Error")?;
    Ok(error_class)
}

#[magnus::wrap(class = "Fullbleed::Engine", free_immediately, size)]
pub struct RbEngine {
    pub inner: FullBleed,
}

impl RbEngine {
    fn builder() -> RbBuilder {
        RbBuilder::new()
    }

    fn render_to_buffer(&self, html: String, css: String) -> Result<magnus::RString, Error> {
        let error_class = get_error_class()?;
        let bytes = self.inner.render_to_buffer(&html, &css).map_err(|e| {
            Error::new(error_class, format!("Render error: {}", e))
        })?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_to_file(&self, html: String, css: String, path: String) -> Result<(), Error> {
        let error_class = get_error_class()?;
        self.inner
            .render_to_file(&html, &css, &path)
            .map_err(|e| {
                Error::new(error_class, format!("Render error: {}", e))
            })?;
        Ok(())
    }

    fn render_batch(&self, html_list: Vec<String>, css: String) -> Result<magnus::RString, Error> {
        let error_class = get_error_class()?;
        let bytes = self
            .inner
            .render_many_to_buffer(&html_list, &css)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_batch_to_file(
        &self,
        html_list: Vec<String>,
        css: String,
        path: String,
    ) -> Result<usize, Error> {
        let error_class = get_error_class()?;
        let bytes_written = self
            .inner
            .render_many_to_file(&html_list, &css, &path)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(bytes_written)
    }

    fn render_batch_with_css(&self, jobs: RArray) -> Result<magnus::RString, Error> {
        let error_class = get_error_class()?;
        let jobs = Self::extract_jobs(jobs, error_class)?;
        let bytes = self
            .inner
            .render_many_to_buffer_with_css(&jobs)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_batch_with_css_to_file(
        &self,
        jobs: RArray,
        path: String,
    ) -> Result<usize, Error> {
        let error_class = get_error_class()?;
        let jobs = Self::extract_jobs(jobs, error_class)?;
        let bytes_written = self
            .inner
            .render_many_to_file_with_css(&jobs, &path)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(bytes_written)
    }

    fn render_batch_parallel(
        &self,
        html_list: Vec<String>,
        css: String,
    ) -> Result<magnus::RString, Error> {
        let error_class = get_error_class()?;
        let bytes = self
            .inner
            .render_many_to_buffer_parallel(&html_list, &css)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_batch_parallel_to_file(
        &self,
        html_list: Vec<String>,
        css: String,
        path: String,
    ) -> Result<usize, Error> {
        let error_class = get_error_class()?;
        let bytes_written = self
            .inner
            .render_many_to_file_parallel(&html_list, &css, &path)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(bytes_written)
    }

    fn render_image_pages(&self, html: String, css: String, dpi: u32) -> Result<RArray, Error> {
        let error_class = get_error_class()?;
        let pages = self
            .inner
            .render_image_pages(&html, &css, dpi)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        let ruby = Ruby::get().unwrap();
        let arr = ruby.ary_new();
        for page in pages {
            arr.push(magnus::RString::from_slice(&page)).unwrap();
        }
        Ok(arr)
    }

    fn render_image_pages_to_dir(
        &self,
        html: String,
        css: String,
        out_dir: String,
        stem: String,
        dpi: u32,
    ) -> Result<Vec<String>, Error> {
        let error_class = get_error_class()?;
        let paths = self
            .inner
            .render_image_pages_to_dir(&html, &css, &out_dir, &stem, dpi)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        Ok(paths
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect())
    }

    fn render_with_page_data(&self, html: String, css: String) -> Result<RArray, Error> {
        let ruby = Ruby::get().unwrap();
        let error_class = get_error_class()?;
        let (bytes, page_data) = self
            .inner
            .render_with_page_data(&html, &css)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        let arr = ruby.ary_new();
        arr.push(magnus::RString::from_slice(&bytes))?;
        match page_data {
            Some(ctx) => arr.push(convert::page_data_to_hash(&ruby, &ctx)?)?,
            None => arr.push(ruby.qnil())?,
        };
        Ok(arr)
    }

    fn render_with_glyph_report(&self, html: String, css: String) -> Result<RArray, Error> {
        let ruby = Ruby::get().unwrap();
        let error_class = get_error_class()?;
        let (bytes, report) = self
            .inner
            .render_with_glyph_report(&html, &css)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        let arr = ruby.ary_new();
        arr.push(magnus::RString::from_slice(&bytes))?;
        arr.push(convert::glyph_report_to_array(&ruby, &report)?)?;
        Ok(arr)
    }

    fn render_with_page_data_and_glyph_report(
        &self,
        html: String,
        css: String,
    ) -> Result<RArray, Error> {
        let ruby = Ruby::get().unwrap();
        let error_class = get_error_class()?;
        let (bytes, page_data, report) = self
            .inner
            .render_with_page_data_and_glyph_report(&html, &css)
            .map_err(|e| Error::new(error_class, format!("Render error: {}", e)))?;
        let arr = ruby.ary_new();
        arr.push(magnus::RString::from_slice(&bytes))?;
        match page_data {
            Some(ctx) => arr.push(convert::page_data_to_hash(&ruby, &ctx)?)?,
            None => arr.push(ruby.qnil())?,
        };
        arr.push(convert::glyph_report_to_array(&ruby, &report)?)?;
        Ok(arr)
    }

    /// Extract an array of [html, css] pairs from a Ruby Array into Vec<(String, String)>.
    fn extract_jobs(
        jobs: RArray,
        error_class: magnus::ExceptionClass,
    ) -> Result<Vec<(String, String)>, Error> {
        let len = jobs.len();
        let mut result = Vec::with_capacity(len);
        for i in 0..len {
            let pair: RArray = jobs
                .entry(i as isize)
                .map_err(|e| Error::new(error_class, format!("Invalid jobs array: {}", e)))?;
            if pair.len() != 2 {
                return Err(Error::new(
                    error_class,
                    format!("Each job must be a [html, css] pair, got array of length {}", pair.len()),
                ));
            }
            let html: String = pair
                .entry(0)
                .map_err(|e| Error::new(error_class, format!("Invalid HTML in job: {}", e)))?;
            let css: String = pair
                .entry(1)
                .map_err(|e| Error::new(error_class, format!("Invalid CSS in job: {}", e)))?;
            result.push((html, css));
        }
        Ok(result)
    }
}

pub fn define_engine(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let engine_class = module.define_class("Engine", ruby.class_object())?;
    engine_class.define_singleton_method("builder", function!(RbEngine::builder, 0))?;
    engine_class.define_method("render_to_buffer", method!(RbEngine::render_to_buffer, 2))?;
    engine_class.define_method("render_to_file", method!(RbEngine::render_to_file, 3))?;
    engine_class.define_method("render_batch", method!(RbEngine::render_batch, 2))?;
    engine_class.define_method("render_batch_to_file", method!(RbEngine::render_batch_to_file, 3))?;
    engine_class.define_method("render_batch_with_css", method!(RbEngine::render_batch_with_css, 1))?;
    engine_class.define_method("render_batch_with_css_to_file", method!(RbEngine::render_batch_with_css_to_file, 2))?;
    engine_class.define_method("render_batch_parallel", method!(RbEngine::render_batch_parallel, 2))?;
    engine_class.define_method("render_batch_parallel_to_file", method!(RbEngine::render_batch_parallel_to_file, 3))?;
    engine_class.define_method("render_image_pages", method!(RbEngine::render_image_pages, 3))?;
    engine_class.define_method("render_image_pages_to_dir", method!(RbEngine::render_image_pages_to_dir, 5))?;
    engine_class.define_method("render_with_page_data", method!(RbEngine::render_with_page_data, 2))?;
    engine_class.define_method("render_with_glyph_report", method!(RbEngine::render_with_glyph_report, 2))?;
    engine_class.define_method("render_with_page_data_and_glyph_report", method!(RbEngine::render_with_page_data_and_glyph_report, 2))?;
    Ok(())
}
