scenario {
  name = "No direct attack while the opponent has a monster, even a set one",
  p0 = { monsters = { { "Celtic Guardian" } } },
  p1 = { monsters = { { "Kuriboh", "set", zone = 3 } } },
}
phase "Battle"
expect_cannot("attack", 0, "direct")
expect_can("attack", 0, 3)
attack(0, 3)
pass_until(0, "Idle")
shot "after the attack"
expect(grave(1):has "Kuriboh", "the set monster was destroyed")
expect_lp(8000, 8000)
