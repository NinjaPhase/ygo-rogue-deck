scenario {
  name = "Round 1 AI: Yugi's AI uses Castle Walls to save Lady of Faith",
  desc = "The rule AI holds a set Castle Walls when Tristan's M-Warrior #1 attacks its Lady of Faith "
    .. "(DEF 800). Using it turns a lost monster into 300 damage for the attacker.",
  phase = "Battle",
  p0 = { monsters = { { "M-Warrior #1" } } },
  p1 = { lp = 3000, monsters = { { "Lady of Faith", "def" } }, spell_traps = { { "Castle Walls" } } },
}
attack(0, 0)
ai_until(0)
pass_until(0, "Idle")
shot "after battle"
expect(grave(1):has "Castle Walls", "the AI activated Castle Walls")
expect_card(mon(1, 0), "Lady of Faith")
expect_lp(7700, 3000)
