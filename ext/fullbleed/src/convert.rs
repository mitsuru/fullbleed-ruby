use fullbleed::{GlyphCoverageReport, PageDataContext, PageDataValue};
use magnus::{prelude::*, Error, IntoValue, RArray, Ruby};

/// Convert a PageDataContext into a Ruby Hash with structure:
/// { "page_count" => N, "pages" => [...], "totals" => {...} }
pub fn page_data_to_hash(ruby: &Ruby, ctx: &PageDataContext) -> Result<magnus::Value, Error> {
    let hash = ruby.hash_new();

    hash.aset("page_count", ctx.page_count)?;

    // Convert pages array
    let pages_arr = ruby.ary_new();
    for page in &ctx.pages {
        let page_hash = ruby.hash_new();
        for (key, value) in page {
            page_hash.aset(key.as_str(), page_data_value_to_ruby(ruby, value)?)?;
        }
        pages_arr.push(page_hash)?;
    }
    hash.aset("pages", pages_arr)?;

    // Convert totals
    let totals_hash = ruby.hash_new();
    for (key, value) in &ctx.totals {
        totals_hash.aset(key.as_str(), page_data_value_to_ruby(ruby, value)?)?;
    }
    hash.aset("totals", totals_hash)?;

    Ok(hash.into_value())
}

/// Convert a single PageDataValue to a Ruby value.
fn page_data_value_to_ruby(ruby: &Ruby, value: &PageDataValue) -> Result<magnus::Value, Error> {
    match value {
        PageDataValue::Every(values) => {
            let arr = ruby.ary_new();
            for v in values {
                arr.push(v.as_str())?;
            }
            Ok(arr.into_value())
        }
        PageDataValue::Count(n) => Ok(ruby.into_value(*n)),
        PageDataValue::Sum { scale, value } => {
            let hash = ruby.hash_new();
            hash.aset("scale", *scale)?;
            hash.aset("value", *value)?;
            Ok(hash.into_value())
        }
    }
}

/// Convert a GlyphCoverageReport into a Ruby Array of Hashes.
/// Each hash: { "codepoint" => N, "character" => "X", "fonts_tried" => [...], "count" => N }
pub fn glyph_report_to_array(ruby: &Ruby, report: &GlyphCoverageReport) -> Result<RArray, Error> {
    let arr = ruby.ary_new();
    for glyph in report.missing() {
        let hash = ruby.hash_new();
        hash.aset("codepoint", glyph.codepoint)?;
        hash.aset("character", glyph.ch.to_string())?;
        let fonts_arr = ruby.ary_new();
        for font in &glyph.fonts_tried {
            fonts_arr.push(font.as_str())?;
        }
        hash.aset("fonts_tried", fonts_arr)?;
        hash.aset("count", glyph.count)?;
        arr.push(hash)?;
    }
    Ok(arr)
}
