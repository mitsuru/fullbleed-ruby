require "spec_helper"

RSpec.describe "Page data and glyph reports" do
  let(:engine) { Fullbleed::Engine.builder.build }
  let(:html) { "<h1>Hello World</h1>" }
  let(:css) { "h1 { color: black; }" }

  describe "#render_with_page_data" do
    it "returns PDF bytes and page data" do
      result = engine.render_with_page_data(html, css)
      expect(result).to be_a(Array)
      expect(result.length).to eq(2)
      expect(result[0][0..3]).to eq("%PDF")
    end
  end

  describe "#render_with_glyph_report" do
    it "returns PDF bytes and glyph report" do
      result = engine.render_with_glyph_report(html, css)
      expect(result).to be_a(Array)
      expect(result.length).to eq(2)
      expect(result[0][0..3]).to eq("%PDF")
      expect(result[1]).to be_a(Array)
    end
  end

  describe "#render_with_page_data_and_glyph_report" do
    it "returns PDF bytes, page data, and glyph report" do
      result = engine.render_with_page_data_and_glyph_report(html, css)
      expect(result).to be_a(Array)
      expect(result.length).to eq(3)
      expect(result[0][0..3]).to eq("%PDF")
      expect(result[2]).to be_a(Array)
    end
  end
end
