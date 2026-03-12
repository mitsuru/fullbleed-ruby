# spec/size_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Size do
  describe ".new" do
    it "creates a size with width and height in points" do
      size = Fullbleed::Size.new(595.0, 842.0)
      expect(size.width).to be_within(0.01).of(595.0)
      expect(size.height).to be_within(0.01).of(842.0)
    end
  end

  describe ".a4" do
    it "returns A4 size" do
      size = Fullbleed::Size.a4
      expect(size.width).to be_within(0.5).of(595.0)
      expect(size.height).to be_within(0.5).of(842.0)
    end
  end

  describe ".letter" do
    it "returns US Letter size" do
      size = Fullbleed::Size.letter
      expect(size.width).to be_within(0.5).of(612.0)
      expect(size.height).to be_within(0.5).of(792.0)
    end
  end

  describe ".from_mm" do
    it "creates a size from millimeters" do
      size = Fullbleed::Size.from_mm(210.0, 297.0)
      expect(size.width).to be_within(1.0).of(595.0)
      expect(size.height).to be_within(1.0).of(842.0)
    end
  end
end
