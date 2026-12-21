scenario {
  name = "The AI answers an attack with Graceful Dice when the average roll wins the battle",
  desc = "Your Celtic Guardian (1400) attacks their Silver Fang (1200): +350 on average saves it and destroys yours, so they roll.",
  p0 = { monsters = { { "Celtic Guardian", zone = 0 } } },
  p1 = { monsters = { { "Silver Fang", zone = 0 } }, spell_traps = { { "Graceful Dice" } } },
}
phase "Battle"
ai_until(0)
attack(0, 0)
ai_until(0)
expect_event { name = "DiceRolled", player = 1 }
