# Fullbleed for Ruby

Ruby bindings for the [Fullbleed](https://github.com/fullbleed-engine/fullbleed-official) HTML/CSS-to-PDF rendering engine. Built as a native extension using [Magnus](https://github.com/matsadler/magnus).

## Requirements

- Ruby >= 3.1
- Rust toolchain (for building from source)

## Installation

Add to your Gemfile:

```ruby
gem "fullbleed"
```

Then:

```bash
bundle install
```

Building from source requires a Rust toolchain. Install via [rustup](https://rustup.rs/) if you don't have one.

## Usage

### Basic rendering

```ruby
require "fullbleed"

engine = Fullbleed::Engine.builder.build

# Render to binary string
pdf_bytes = engine.render_to_buffer("<h1>Hello</h1>", "h1 { color: black; }")
File.binwrite("output.pdf", pdf_bytes)

# Render directly to file
engine.render_to_file("<h1>Hello</h1>", "h1 { color: black; }", "output.pdf")
```

### Builder options

```ruby
engine = Fullbleed::Engine.builder
  .page_size(:a4)                    # :a4, :letter, or Size object
  .margins(top: 36, right: 36, bottom: 36, left: 36)
  .margin_all(36.0)                  # uniform margins shorthand
  .pdf_version(:pdf17)               # :pdf17 or :pdf20
  .pdf_profile(:none)                # :none, :pdf_a2b, :pdf_x4, :tagged
  .color_space(:rgb)                 # :rgb or :cmyk
  .document_title("My Document")
  .document_lang("ja")
  .unicode_support(true)
  .register_font_dir("/path/to/fonts")
  .register_font_file("/path/to/font.ttf")
  .reuse_xobjects(true)
  .svg_form_xobjects(true)
  .svg_raster_fallback(true)
  .shape_text(true)
  .jit_mode(:off)                    # :off, :plan, or :replay
  .debug_log("/tmp/debug.log")
  .perf_log("/tmp/perf.log")
  .page_margin(1, Fullbleed::Margins.all(72.0))  # per-page margins
  .output_intent(
    icc_profile: icc_bytes,
    identifier: "Custom RGB",
    num_components: 3,
    info: "sRGB IEC61966-2.1"        # optional
  )
  .build
```

### Page sizes

```ruby
# Preset sizes
size = Fullbleed::Size.a4       # 595pt x 842pt
size = Fullbleed::Size.letter   # 612pt x 792pt

# Custom size in points
size = Fullbleed::Size.new(500.0, 700.0)

# Custom size from millimeters
size = Fullbleed::Size.from_mm(210.0, 297.0)

size.width   # => 595.0
size.height  # => 842.0
```

### Margins

```ruby
# Keyword arguments (in points)
margins = Fullbleed::Margins.new(top: 36, right: 24, bottom: 36, left: 24)

# Uniform margins
margins = Fullbleed::Margins.all(36.0)

margins.top    # => 36.0
margins.right  # => 24.0
```

### Watermarks

Watermarks can be added via `WatermarkSpec` or builder shorthand methods.

```ruby
# Using WatermarkSpec (full control)
spec = Fullbleed::WatermarkSpec.text("DRAFT", opacity: 0.3, rotation: -45.0, layer: :overlay)
spec = Fullbleed::WatermarkSpec.html("<div>CONFIDENTIAL</div>", opacity: 0.2)
spec = Fullbleed::WatermarkSpec.image("/path/to/logo.png", layer: :background)

engine = Fullbleed::Engine.builder
  .watermark(spec)
  .build

# Builder shorthand methods
engine = Fullbleed::Engine.builder
  .watermark_text("DRAFT")
  .build

engine = Fullbleed::Engine.builder
  .watermark_html("<div>CONFIDENTIAL</div>")
  .build

engine = Fullbleed::Engine.builder
  .watermark_image("/path/to/logo.png")
  .build
```

### Asset bundles

Bundle external assets (CSS, fonts, images) for use in rendering.

```ruby
bundle = Fullbleed::AssetBundle.new
asset = bundle.add_file("/path/to/style.css", Fullbleed::AssetKind::CSS)
bundle.add_file("/path/to/font.woff2", Fullbleed::AssetKind::FONT, name: "custom.woff2")
bundle.add_file("/path/to/logo.png", Fullbleed::AssetKind::IMAGE, trusted: true)

# Get combined CSS from all CSS assets in the bundle
combined_css = bundle.css

# Asset info
info = asset.info
# => { name: "style.css", kind: "css", bytes: 1234, trusted: false, source: "/path/to/style.css" }

# Register bundle with engine
engine = Fullbleed::Engine.builder
  .register_bundle(bundle)
  .build

# Available asset kinds
Fullbleed::AssetKind::CSS
Fullbleed::AssetKind::FONT
Fullbleed::AssetKind::IMAGE
Fullbleed::AssetKind::PDF
Fullbleed::AssetKind::SVG
Fullbleed::AssetKind::OTHER
```

### Batch rendering

Render multiple HTML pages into a single PDF.

```ruby
engine = Fullbleed::Engine.builder.build

pages = ["<h1>Page 1</h1>", "<h1>Page 2</h1>", "<h1>Page 3</h1>"]
css = "h1 { color: black; }"

# To buffer
pdf_bytes = engine.render_batch(pages, css)

# To file (returns bytes written)
bytes_written = engine.render_batch_to_file(pages, css, "output.pdf")

# With individual CSS per page
jobs = [
  ["<h1>Page 1</h1>", "h1 { color: red; }"],
  ["<h1>Page 2</h1>", "h1 { color: blue; }"],
]
pdf_bytes = engine.render_batch_with_css(jobs)
bytes_written = engine.render_batch_with_css_to_file(jobs, "output.pdf")

# Parallel rendering (uses multiple threads)
pdf_bytes = engine.render_batch_parallel(pages, css)
bytes_written = engine.render_batch_parallel_to_file(pages, css, "output.pdf")
```

### Image rendering

Render HTML pages as PNG images.

```ruby
engine = Fullbleed::Engine.builder.build

# Returns array of PNG binary strings (one per page)
png_pages = engine.render_image_pages("<h1>Hello</h1>", "h1 { color: black; }", 300)
File.binwrite("page_1.png", png_pages[0])

# Render to directory (returns array of file paths)
paths = engine.render_image_pages_to_dir(
  "<h1>Hello</h1>",
  "h1 { color: black; }",
  "/tmp/output",    # output directory
  "page",           # filename stem
  300               # DPI
)
# => ["/tmp/output/page_001.png", ...]
```

### Page data and glyph reports

Get structured metadata about the rendered PDF.

```ruby
engine = Fullbleed::Engine.builder.build

# Page data: page count, per-page metadata, totals
pdf_bytes, page_data = engine.render_with_page_data(html, css)
# page_data => { "page_count" => 2, "pages" => [...], "totals" => {...} }

# Glyph coverage report: find missing glyphs
pdf_bytes, missing_glyphs = engine.render_with_glyph_report(html, css)
# missing_glyphs => [{ "codepoint" => 65, "character" => "A", "fonts_tried" => [...], "count" => 1 }, ...]

# Both at once
pdf_bytes, page_data, missing_glyphs = engine.render_with_page_data_and_glyph_report(html, css)
```

### Module-level utility functions

```ruby
# Concatenate CSS fragments
combined = Fullbleed.concat_css(["body { margin: 0; }", "h1 { color: red; }"])

# Inspect a PDF file
info = Fullbleed.inspect_pdf("document.pdf")
# => { "ok" => true, "page_count" => 5, "pdf_version" => "1.7", "encrypted" => false,
#      "file_size_bytes" => 12345, "path" => "document.pdf" }

# Extract text from PDF pages
texts = Fullbleed.extract_pdf_page_texts("document.pdf")
# => ["Page 1 text...", "Page 2 text...", ...]

# Template composition: stamp overlay PDF onto template PDF
result = Fullbleed.finalize_stamp_pdf("template.pdf", "overlay.pdf", "output.pdf")
# => { "ok" => true, "bytes_written" => 54321, "pages_written" => 3 }
```

### Error handling

```ruby
begin
  engine.render_to_buffer(html, css)
rescue Fullbleed::Error => e
  puts "Render failed: #{e.message}"
rescue ArgumentError => e
  puts "Invalid argument: #{e.message}"
end
```

## Development

```bash
bundle install
bundle exec rake compile
bundle exec rspec
```

## License

AGPL-3.0 — see [LICENSE](LICENSE) for details. This gem links to the [Fullbleed](https://github.com/fullbleed-engine/fullbleed-official) engine, which is licensed under AGPL-3.0.
