# spec/margins_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Margins do
  describe ".new" do
    it "creates margins with top, right, bottom, left" do
      m = Fullbleed::Margins.new(top: 10.0, right: 20.0, bottom: 30.0, left: 40.0)
      expect(m.top).to be_within(0.01).of(10.0)
      expect(m.right).to be_within(0.01).of(20.0)
      expect(m.bottom).to be_within(0.01).of(30.0)
      expect(m.left).to be_within(0.01).of(40.0)
    end
  end

  describe ".all" do
    it "creates uniform margins" do
      m = Fullbleed::Margins.all(36.0)
      expect(m.top).to be_within(0.01).of(36.0)
      expect(m.right).to be_within(0.01).of(36.0)
      expect(m.bottom).to be_within(0.01).of(36.0)
      expect(m.left).to be_within(0.01).of(36.0)
    end
  end
end
