scenario {
  name = "Attacking a stronger face-down defender",
  desc = "Silver Fang (1200 ATK) attacks a set Mystical Elf (2000 DEF): the Elf is flipped face-up, the attacker's controller takes 800, nothing is destroyed.",
  p0 = { monsters = { { "Silver Fang" } } },
  p1 = { monsters = { { "Mystical Elf", "set" } } },
}
phase "Battle"
shot "before the attack"
attack(0, 0)
pass_until(0, "Idle")
shot "after the battle"
expect_card(mon(0, 0), "Silver Fang", "attacker survives")
expect_card(mon(1, 0), "Mystical Elf", "defender survives")
expect_eq(card(mon(1, 0)).pos, "def", "the Elf is face-up in Defense")
expect_lp(7200, 8000)
