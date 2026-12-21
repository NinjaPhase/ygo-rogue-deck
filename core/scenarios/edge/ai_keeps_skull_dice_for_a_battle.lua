scenario {
  name = "The AI keeps Skull Dice when the average roll changes nothing",
  desc = "Your Blue-Eyes (3000) attacks their Silver Fang (1200): -350 on average doesn't save it, so they don't roll.",
  p0 = { monsters = { { "Blue-Eyes White Dragon", zone = 0 } } },
  p1 = { monsters = { { "Silver Fang", zone = 0 } }, spell_traps = { { "Skull Dice" } } },
}
phase "Battle"
ai_until(0)
attack(0, 0)
ai_until(0)
for _, e in ipairs(events()) do
  expect(e.name ~= "DiceRolled", "they kept Skull Dice")
end
expect(not grave(1):has "Skull Dice", "still Set")
