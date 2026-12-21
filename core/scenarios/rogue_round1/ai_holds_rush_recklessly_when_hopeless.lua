scenario {
  name = "Round 1 AI: no Rush Recklessly for a monster in Defense Position",
  desc = "Masaki (ATK 1100) attacks the AI's Curtain of the Dark Ones (DEF 500): 700 more ATK "
    .. "does nothing for a defender, so the AI keeps Rush Recklessly.",
  phase = "Battle",
  p0 = { monsters = { { "Masaki the Legendary Swordsman" } } },
  p1 = { lp = 3000, monsters = { { "Curtain of the Dark Ones", "def" } }, spell_traps = { { "Rush Recklessly" } } },
}
attack(0, 0)
ai_until(0)
pass_until(0, "Idle")
shot "after battle"
expect_card(st(1, 0), "Rush Recklessly")
expect(grave(1):has "Curtain of the Dark Ones", "the defender was destroyed")
