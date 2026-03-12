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
  .pdf_version(:pdf17)               # :pdf17 or :pdf20
  .pdf_profile(:none)                # :none, :pdf_a2b, :pdf_x4, :tagged
  .color_space(:rgb)                 # :rgb or :cmyk
  .document_title("My Document")
  .document_lang("ja")
  .unicode_support(true)
  .register_font_dir("/path/to/fonts")
  .register_font_file("/path/to/font.ttf")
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
