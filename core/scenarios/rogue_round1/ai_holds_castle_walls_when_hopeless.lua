scenario {
  name = "Round 1 AI: no Castle Walls when it can't save the monster",
  desc = "Tristan's Masaki (ATK 1100) attacks the AI's Curtain of the Dark Ones (DEF 500): "
    .. "500 more DEF still loses, so the AI keeps Castle Walls for later.",
  phase = "Battle",
  p0 = { monsters = { { "Masaki the Legendary Swordsman" } } },
  p1 = { lp = 3000, monsters = { { "Curtain of the Dark Ones", "def" } }, spell_traps = { { "Castle Walls" } } },
}
attack(0, 0)
ai_until(0)
pass_until(0, "Idle")
shot "after battle"
expect_card(st(1, 0), "Castle Walls")
expect(grave(1):has "Curtain of the Dark Ones", "the defender was destroyed")
