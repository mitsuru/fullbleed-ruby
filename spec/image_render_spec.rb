require "spec_helper"

RSpec.describe "Image rendering" do
  let(:engine) { Fullbleed::Engine.builder.build }
  let(:html) { "<h1>Hello</h1>" }
  let(:css) { "h1 { color: black; }" }

  describe "#render_image_pages" do
    it "renders HTML to PNG page images" do
      pages = engine.render_image_pages(html, css, 72)
      expect(pages).to be_a(Array)
      expect(pages.length).to be >= 1
      # PNG magic bytes: 0x89 0x50 0x4E 0x47
      expect(pages[0][0..3].bytes).to eq([137, 80, 78, 71])
    end
  end

  describe "#render_image_pages_to_dir" do
    it "renders HTML to PNG files in a directory" do
      Dir.mktmpdir do |dir|
        paths = engine.render_image_pages_to_dir(html, css, dir, "page", 72)
        expect(paths).to be_a(Array)
        expect(paths.length).to be >= 1
        expect(File.exist?(paths[0])).to be true
        # Verify PNG content
        expect(File.binread(paths[0])[0..3].bytes).to eq([137, 80, 78, 71])
      end
    end
  end
end
