scenario {
  name = "Equal ATK: both monsters are destroyed",
  desc = "Celtic Guardian (1400) attacks another Celtic Guardian (1400). Both are destroyed by battle and nobody takes damage.",
  p0 = { monsters = { { "Celtic Guardian" } } },
  p1 = { monsters = { { "Celtic Guardian", zone = 2 } } },
}
phase "Battle"
shot "before the attack"
attack(0, 2)
pass_until(0, "Idle")
shot "after the battle"
expect_card(mon(0, 0), nil, "attacker gone")
expect_card(mon(1, 2), nil, "defender gone")
expect(grave(0):has "Celtic Guardian", "attacker in p0's GY")
expect(grave(1):has "Celtic Guardian", "defender in p1's GY")
expect_event { name = "Destroyed", player = 0, battle = true }
expect_lp(8000, 8000)
