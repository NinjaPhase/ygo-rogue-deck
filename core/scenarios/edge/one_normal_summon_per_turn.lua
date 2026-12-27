scenario {
  name = "One Normal Summon or Set per turn; a Tribute Summon uses it",
  desc = "After a Tribute Summon no other monster can be Normal Summoned or Set that turn, but a monster set on an earlier turn can still be Flip Summoned.",
  p0 = {
    hand = { "Summoned Skull", "Silver Fang" },
    monsters = { { "Celtic Guardian" }, { "Mystical Elf", "set" } },
  },
}
summon("Summoned Skull", { 0 })
pass_until(0, "Idle")
expect_card(mon(0, 0), "Summoned Skull", "Skull is in the Tribute's zone")
expect(grave(0):has "Celtic Guardian", "the tribute went to the GY")
expect_cannot("summon", "Silver Fang")
expect_cannot("set", "Silver Fang")
expect_can("flip", 1)
shot "after the Tribute Summon"
