-- Kuriboh, discarded in the opponent's damage calculation: it rises out of
-- the hand, bursts, and goes on to the GY from there.
scenario {
  name = "Kuriboh activates from the hand, then goes to the GY",
  desc = "A monster discarded for its own effect",
  p0 = { hand = { "Mystical Elf", "Kuriboh", "Kuriboh" } },
  p1 = { monsters = { { "Summoned Skull", zone = 3 } } },
}
end_turn()
phase("Battle")
attack(3, "direct")
pass_until(0, "Window")
for _ = 1, 4 do
  if pcall(activate, "Kuriboh") then break end
  pass()
  pass_until(0, "Window")
end
for i = 1, 24 do shot("kuriboh " .. i, { settle = false, ms = 90 }) end
expect_lp(8000, 8000)
