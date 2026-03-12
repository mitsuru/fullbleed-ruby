# spec/fullbleed_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Builder do
  describe "builder pattern" do
    it "creates a builder and chains methods" do
      builder = Fullbleed::Engine.builder
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts page_size as symbol" do
      builder = Fullbleed::Engine.builder.page_size(:a4)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts page_size as Size object" do
      size = Fullbleed::Size.new(500.0, 700.0)
      builder = Fullbleed::Engine.builder.page_size(size)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts margins as keyword args" do
      builder = Fullbleed::Engine.builder.margins(top: 36, right: 36, bottom: 36, left: 36)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts margins as Margins object" do
      margins = Fullbleed::Margins.all(36.0)
      builder = Fullbleed::Engine.builder.margins(margins)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts unicode_support" do
      builder = Fullbleed::Engine.builder.unicode_support(true)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts pdf_version" do
      builder = Fullbleed::Engine.builder.pdf_version(:pdf17)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts pdf_profile" do
      builder = Fullbleed::Engine.builder.pdf_profile(:none)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts color_space" do
      builder = Fullbleed::Engine.builder.color_space(:rgb)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts document_title" do
      builder = Fullbleed::Engine.builder.document_title("Test")
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts document_lang" do
      builder = Fullbleed::Engine.builder.document_lang("en")
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "builds an engine" do
      engine = Fullbleed::Engine.builder.build
      expect(engine).to be_a(Fullbleed::Engine)
    end
  end
end

RSpec.describe Fullbleed::Error do
  it "inherits from StandardError" do
    expect(Fullbleed::Error.ancestors).to include(StandardError)
  end

  it "is raised on render errors" do
    expect(Fullbleed::Error).to be < StandardError
  end
end

RSpec.describe "Builder argument errors" do
  it "raises ArgumentError on invalid page size symbol" do
    expect {
      Fullbleed::Engine.builder.page_size(:invalid_size)
    }.to raise_error(ArgumentError, /Unknown page size/)
  end

  it "raises ArgumentError on invalid pdf_version symbol" do
    expect {
      Fullbleed::Engine.builder.pdf_version(:invalid)
    }.to raise_error(ArgumentError, /Unknown PDF version/)
  end
end

RSpec.describe Fullbleed::Engine do
  let(:engine) { Fullbleed::Engine.builder.build }

  describe ".builder" do
    it "returns a new Builder" do
      expect(Fullbleed::Engine.builder).to be_a(Fullbleed::Builder)
    end
  end

  describe "#render_to_buffer" do
    it "renders HTML/CSS to PDF bytes" do
      html = "<h1>Hello World</h1>"
      css = "h1 { color: black; }"
      result = engine.render_to_buffer(html, css)

      expect(result).to be_a(String)
      expect(result.encoding).to eq(Encoding::ASCII_8BIT)
      expect(result[0..3]).to eq("%PDF")
    end
  end

  describe "#render_to_file" do
    it "renders HTML/CSS to a PDF file" do
      html = "<h1>Hello World</h1>"
      css = "h1 { color: black; }"
      path = File.join(Dir.tmpdir, "fullbleed_test_#{$$}.pdf")

      begin
        engine.render_to_file(html, css, path)
        expect(File.exist?(path)).to be true
        content = File.binread(path)
        expect(content[0..3]).to eq("%PDF")
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end
end
