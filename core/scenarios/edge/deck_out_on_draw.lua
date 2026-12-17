scenario {
  name = "Drawing from an empty Deck loses the duel",
  p1 = { deck = {} },
}
end_turn()
expect(result() ~= nil, "the duel is over")
expect_eq(result().winner, 0, "winner")
expect_eq(result().reason, "DeckOut", "reason")
