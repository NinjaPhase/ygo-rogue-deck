scenario {
  name = "A Shadow Duel's HUD: red, with the marquee, and a damage pop",
  desc = "Shown as a boss round: the HUD turns red, the marquee runs along the top, and a direct attack pops its damage.",
  shadow = true,
  p0 = { monsters = { { "Celtic Guardian" } } },
  p1 = { lp = 4500 },
}
shot "before"
phase "Battle"
attack(0, "direct")
pass_until(0, "Idle")
shot("damage", { settle = false, ms = 1100 })
expect_lp(8000, 3100)
shot "after"
