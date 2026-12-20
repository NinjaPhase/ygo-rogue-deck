scenario {
  name = "A Special Summoned monster can attack, but can't change position that turn",
  desc = "A monster Special Summoned by Monster Reborn may attack the turn it arrives; like any monster summoned this turn, its battle position can't be changed.",
  p0 = { hand = { "Monster Reborn" }, grave = { "Summoned Skull" } },
  p1 = { monsters = { { "Celtic Guardian" } } },
}
activate("Monster Reborn", { gy(0, 0) })
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
pass_until(0, "Idle")
expect_card(mon(0, 2), "Summoned Skull", "revived into zone 2")
expect_cannot("change_position", 2)
phase "Battle"
expect_can("attack", 2, 0)
attack(2, 0)
pass_until(0, "Idle")
shot "after the attack"
expect(grave(1):has "Celtic Guardian", "the revived Skull destroyed Celtic Guardian")
expect_lp(8000, 6900)
