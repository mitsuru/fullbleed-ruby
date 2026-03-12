require "spec_helper"

RSpec.describe "Module-level functions" do
  describe "Fullbleed.concat_css" do
    it "concatenates CSS parts" do
      result = Fullbleed.concat_css(["h1 { color: red; }", "p { margin: 0; }"])
      expect(result).to include("h1 { color: red; }")
      expect(result).to include("p { margin: 0; }")
    end

    it "returns empty string for empty array" do
      expect(Fullbleed.concat_css([])).to eq("")
    end
  end

  describe "Fullbleed.inspect_pdf" do
    it "inspects a PDF file" do
      engine = Fullbleed::Engine.builder.build
      path = File.join(Dir.tmpdir, "inspect_test_#{$$}.pdf")
      begin
        engine.render_to_file("<h1>Test</h1>", "h1 { color: black; }", path)
        report = Fullbleed.inspect_pdf(path)
        expect(report).to be_a(Hash)
        expect(report["ok"]).to eq(true)
        expect(report["page_count"]).to be >= 1
        expect(report["pdf_version"]).to be_a(String)
        expect(report["encrypted"]).to eq(false)
        expect(report["file_size_bytes"]).to be > 0
        expect(report["path"]).to eq(path)
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end

  describe "Fullbleed.extract_pdf_page_texts" do
    it "extracts text from a PDF file" do
      engine = Fullbleed::Engine.builder.build
      path = File.join(Dir.tmpdir, "extract_test_#{$$}.pdf")
      begin
        engine.render_to_file("<h1>Hello World</h1>", "h1 { color: black; }", path)
        texts = Fullbleed.extract_pdf_page_texts(path)
        expect(texts).to be_a(Array)
        expect(texts.length).to be >= 1
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end

  describe "Fullbleed.finalize_stamp_pdf" do
    it "stamps overlay onto template" do
      engine = Fullbleed::Engine.builder.build

      template_path = File.join(Dir.tmpdir, "template_#{$$}.pdf")
      overlay_path = File.join(Dir.tmpdir, "overlay_#{$$}.pdf")
      out_path = File.join(Dir.tmpdir, "stamped_#{$$}.pdf")

      begin
        engine.render_to_file("<h1>Template</h1>", "h1 { color: gray; }", template_path)
        engine.render_to_file("<h1>Overlay</h1>", "h1 { color: red; }", overlay_path)

        result = Fullbleed.finalize_stamp_pdf(template_path, overlay_path, out_path)
        expect(result).to be_a(Hash)
        expect(result["ok"]).to be true
        expect(File.exist?(out_path)).to be true
        expect(File.binread(out_path)[0..3]).to eq("%PDF")
      ensure
        [template_path, overlay_path, out_path].each { |p| File.delete(p) if File.exist?(p) }
      end
    end
  end
end
