scenario {
  name = "Round 1: Castle Walls saves Lady of Faith from M-Warrior #1",
  desc = "Tristan's M-Warrior #1 (ATK 1000) attacks Yugi's Lady of Faith in Defense (DEF 800). "
    .. "Castle Walls raises her DEF to 1300 until the end of the turn: she survives, Tristan takes 300.",
  phase = "Battle",
  p0 = { monsters = { { "M-Warrior #1" } } },
  p1 = { lp = 3000, monsters = { { "Lady of Faith", "def" } }, spell_traps = { { "Castle Walls" } } },
}
attack(0, 0)
pass_until(1, "Window")
shot "attack declared"
activate("Castle Walls", { mon(1, 0) })
pass_until(0, "Idle")
shot "after battle"
expect_card(mon(1, 0), "Lady of Faith")
expect_eq(card(mon(1, 0)).def, 1300, "Lady of Faith's DEF this turn")
expect_lp(7700, 3000)
expect(grave(1):has "Castle Walls", "Castle Walls went to the Graveyard")
end_turn()
expect_eq(card(mon(1, 0)).def, 800, "Lady of Faith's DEF once the turn ended")
