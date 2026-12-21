scenario {
  name = "Round 1 AI: a flat DEF boost is read from the card's script, not its id",
  desc = "Masaki (ATK 1100) attacks the AI's Curtain of the Dark Ones (DEF 500): The Reliable Guardian's "
    .. "700 DEF (1200) saves it, so the AI uses it.",
  phase = "Battle",
  p0 = { monsters = { { "Masaki the Legendary Swordsman" } } },
  p1 = { lp = 3000, monsters = { { "Curtain of the Dark Ones", "def" } }, spell_traps = { { "The Reliable Guardian" } } },
}
attack(0, 0)
ai_until(0)
pass_until(0, "Idle")
shot "after battle"
expect(grave(1):has "The Reliable Guardian", "the AI used it")
expect(not grave(1):has "Curtain of the Dark Ones", "the defender survived")
