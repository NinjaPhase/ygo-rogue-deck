scenario {
  name = "Pot of Greed can't be activated with fewer than 2 cards in the Deck",
  desc = "Ruling (EDOPro: Duel.IsPlayerCanDraw(tp, 2) in its target check): a card that draws 2 can't be activated unless its player can draw 2.",
  known_bug = "Pot of Greed is activatable with 1 card in the Deck",
  p0 = { hand = { "Pot of Greed" }, deck = { "Silver Fang" } },
}
shot "1 card in the deck"
expect_cannot("activate", "Pot of Greed")
