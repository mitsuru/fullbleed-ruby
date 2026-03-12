use magnus::{function, prelude::*, Error, RArray, RHash, Ruby};
use std::path::Path;

fn get_error_class() -> Result<magnus::ExceptionClass, Error> {
    let ruby = Ruby::get().unwrap();
    let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
    let error_class: magnus::ExceptionClass = module.const_get("Error")?;
    Ok(error_class)
}

fn concat_css(parts: RArray) -> Result<String, Error> {
    let strings: Vec<String> = parts.to_vec()?;
    Ok(strings.join("\n"))
}

fn inspect_pdf(path: String) -> Result<RHash, Error> {
    let error_class = get_error_class()?;
    let report =
        fullbleed::inspect_pdf_path(Path::new(&path)).map_err(|e| Error::new(error_class, e.to_string()))?;

    let ruby = Ruby::get().unwrap();
    let hash = ruby.hash_new();
    hash.aset("ok", true)?;
    hash.aset("page_count", report.page_count)?;
    hash.aset("pdf_version", report.pdf_version)?;
    hash.aset("encrypted", report.encrypted)?;
    hash.aset("file_size_bytes", report.file_size_bytes)?;
    hash.aset("path", path)?;
    Ok(hash)
}

fn extract_pdf_page_texts(path: String) -> Result<RArray, Error> {
    let error_class = get_error_class()?;
    let doc = lopdf::Document::load(Path::new(&path))
        .map_err(|e| Error::new(error_class, format!("PDF parse error: {}", e)))?;

    let ruby = Ruby::get().unwrap();
    let result = ruby.ary_new();
    let pages = doc.get_pages();

    // Collect and sort page numbers to ensure consistent ordering
    let mut page_nums: Vec<u32> = pages.keys().copied().collect();
    page_nums.sort();

    for page_num in page_nums {
        let chunks = doc.extract_text_chunks(&[page_num]);
        let mut page_text = String::new();
        for chunk in chunks {
            match chunk {
                Ok(text) => {
                    let trimmed = text.trim().to_string();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if !page_text.is_empty() {
                        page_text.push('\n');
                    }
                    page_text.push_str(&trimmed);
                }
                Err(_) => {}
            }
        }
        result.push(page_text)?;
    }

    Ok(result)
}

fn finalize_stamp_pdf(
    template_path: String,
    overlay_path: String,
    output_path: String,
) -> Result<RHash, Error> {
    let error_class = get_error_class()?;
    let summary = fullbleed::stamp_overlay_on_template_pdf(
        Path::new(&template_path),
        Path::new(&overlay_path),
        Path::new(&output_path),
        None,
        0.0,
        0.0,
    )
    .map_err(|e| Error::new(error_class, e.to_string()))?;

    let file_size = std::fs::metadata(Path::new(&output_path))
        .map(|m| m.len())
        .unwrap_or(0);

    let ruby = Ruby::get().unwrap();
    let hash = ruby.hash_new();
    hash.aset("ok", true)?;
    hash.aset("bytes_written", file_size)?;
    hash.aset("pages_written", summary.pages_written)?;
    Ok(hash)
}

pub fn define_util(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    module.define_module_function("concat_css", function!(concat_css, 1))?;
    module.define_module_function("inspect_pdf", function!(inspect_pdf, 1))?;
    module.define_module_function("extract_pdf_page_texts", function!(extract_pdf_page_texts, 1))?;
    module.define_module_function("finalize_stamp_pdf", function!(finalize_stamp_pdf, 3))?;
    Ok(())
}
