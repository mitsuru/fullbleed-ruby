require "spec_helper"

RSpec.describe "Batch rendering" do
  let(:engine) { Fullbleed::Engine.builder.build }
  let(:html_list) { ["<h1>Page 1</h1>", "<h1>Page 2</h1>", "<h1>Page 3</h1>"] }
  let(:css) { "h1 { color: black; }" }

  describe "#render_batch" do
    it "renders multiple HTML documents to a single PDF" do
      result = engine.render_batch(html_list, css)
      expect(result).to be_a(String)
      expect(result.encoding).to eq(Encoding::ASCII_8BIT)
      expect(result[0..3]).to eq("%PDF")
    end
  end

  describe "#render_batch_to_file" do
    it "renders to file and returns bytes written" do
      path = File.join(Dir.tmpdir, "batch_test_#{$$}.pdf")
      begin
        bytes_written = engine.render_batch_to_file(html_list, css, path)
        expect(bytes_written).to be > 0
        expect(File.binread(path)[0..3]).to eq("%PDF")
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end

  describe "#render_batch_with_css" do
    it "renders with per-document CSS" do
      jobs = [["<h1>Red</h1>", "h1 { color: red; }"], ["<h1>Blue</h1>", "h1 { color: blue; }"]]
      result = engine.render_batch_with_css(jobs)
      expect(result[0..3]).to eq("%PDF")
    end
  end

  describe "#render_batch_with_css_to_file" do
    it "renders with per-document CSS to file" do
      jobs = [["<h1>Red</h1>", "h1 { color: red; }"], ["<h1>Blue</h1>", "h1 { color: blue; }"]]
      path = File.join(Dir.tmpdir, "batch_css_test_#{$$}.pdf")
      begin
        bytes_written = engine.render_batch_with_css_to_file(jobs, path)
        expect(bytes_written).to be > 0
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end

  describe "#render_batch_parallel" do
    it "renders in parallel" do
      result = engine.render_batch_parallel(html_list, css)
      expect(result[0..3]).to eq("%PDF")
    end
  end

  describe "#render_batch_parallel_to_file" do
    it "renders in parallel to file" do
      path = File.join(Dir.tmpdir, "batch_par_test_#{$$}.pdf")
      begin
        bytes_written = engine.render_batch_parallel_to_file(html_list, css, path)
        expect(bytes_written).to be > 0
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end
end
