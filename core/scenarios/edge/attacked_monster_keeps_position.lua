scenario {
  name = "A monster that attacked can't change position in Main Phase 2",
  p0 = { monsters = { { "Celtic Guardian" } } },
}
expect_can("change_position", 0)
phase "Battle"
attack(0, "direct")
pass_until(0, "Idle")
expect_lp(8000, 6600)
phase "Main2"
shot "Main Phase 2"
expect_cannot("change_position", 0)
