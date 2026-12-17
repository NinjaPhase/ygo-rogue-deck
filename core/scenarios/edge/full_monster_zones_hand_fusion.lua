scenario {
  name = "Full Monster Zones: Polymerization with only hand materials can't be activated",
  desc = "All 5 Monster Zones used and both materials in hand: there is no zone for the Fusion Monster.",
  p0 = {
    hand = { "Polymerization", "Gaia The Fierce Knight", "Curse of Dragon" },
    monsters = { { "Silver Fang" }, { "Silver Fang" }, { "Silver Fang" }, { "Silver Fang" }, { "Silver Fang" } },
    extra = { "Gaia the Dragon Champion" },
  },
}
shot "zones full"
expect_cannot("activate", "Polymerization")
